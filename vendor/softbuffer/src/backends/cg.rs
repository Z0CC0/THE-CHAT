//! Softbuffer implementation using CoreGraphics.
use crate::backend_interface::*;
use crate::error::InitError;
use crate::{Rect, SoftBufferError};
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2::{define_class, msg_send, AllocAnyThread, DefinedClass, MainThreadMarker, Message};
use objc2_core_foundation::CGPoint;
use objc2_foundation::{
    ns_string, NSDictionary, NSKeyValueChangeKey, NSKeyValueChangeNewKey,
    NSKeyValueObservingOptions, NSNumber, NSObject, NSObjectNSKeyValueObserverRegistration,
    NSString, NSValue,
};
use objc2_quartz_core::{kCAGravityTopLeft, CALayer, CATransaction};
use raw_window_handle::{HasDisplayHandle, HasWindowHandle, RawWindowHandle};

use std::ffi::c_void;
use std::marker::PhantomData;
use std::num::NonZeroU32;
use std::ops::Deref;
use std::ptr::{self, NonNull};

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "SoftbufferObserver"]
    #[ivars = SendCALayer]
    #[derive(Debug)]
    struct Observer;

    /// NSKeyValueObserving
    impl Observer {
        #[unsafe(method(observeValueForKeyPath:ofObject:change:context:))]
        fn observe_value(
            &self,
            key_path: Option<&NSString>,
            _object: Option<&AnyObject>,
            change: Option<&NSDictionary<NSKeyValueChangeKey, AnyObject>>,
            _context: *mut c_void,
        ) {
            self.update(key_path, change);
        }
    }
);

impl Observer {
    fn new(layer: &CALayer) -> Retained<Self> {
        let this = Self::alloc().set_ivars(SendCALayer(layer.retain()));
        unsafe { msg_send![super(this), init] }
    }

    fn update(
        &self,
        key_path: Option<&NSString>,
        change: Option<&NSDictionary<NSKeyValueChangeKey, AnyObject>>,
    ) {
        let layer = self.ivars();

        let change =
            change.expect("requested a change dictionary in `addObserver`, but none was provided");
        let new = change
            .objectForKey(unsafe { NSKeyValueChangeNewKey })
            .expect("requested change dictionary did not contain `NSKeyValueChangeNewKey`");

        // NOTE: Setting these values usually causes a quarter second animation to occur, which is
        // undesirable.
        //
        // However, since we're setting them inside an observer, there already is a transaction
        // ongoing, and as such we don't need to wrap this in a `CATransaction` ourselves.

        if key_path == Some(ns_string!("contentsScale")) {
            let new = new.downcast::<NSNumber>().unwrap();
            let scale_factor = new.as_cgfloat();

            // Set the scale factor of the layer to match the root layer when it changes (e.g. if
            // moved to a different monitor, or monitor settings changed).
            layer.setContentsScale(scale_factor);
        } else if key_path == Some(ns_string!("bounds")) {
            let new = new.downcast::<NSValue>().unwrap();
            let bounds = new.get_rect().expect("new bounds value was not CGRect");

            // Set `bounds` and `position` so that the new layer is inside the superlayer.
            //
            // This differs from just setting the `bounds`, as it also takes into account any
            // translation that the superlayer may have that we'd want to preserve.
            layer.setFrame(bounds);
        } else {
            panic!("unknown observed keypath {key_path:?}");
        }
    }
}

#[derive(Debug)]
pub struct CGImpl<D, W> {
    /// Our layer.
    layer: SendCALayer,
    /// The layer that our layer was created from.
    ///
    /// Can also be retrieved from `layer.superlayer()`.
    root_layer: SendCALayer,
    observer: Retained<Observer>,
    /// Up to three surfaces, used in turn.
    pool: Vec<Shared>,
    /// For how many frames in a row one of the three was not needed.
    unused: u32,
    /// How many frames have been presented.
    frame: u64,
    /// The width of the underlying buffer.
    width: usize,
    /// The height of the underlying buffer.
    height: usize,
    window_handle: W,
    _display: PhantomData<D>,
}

impl<D, W> Drop for CGImpl<D, W> {
    fn drop(&mut self) {
        // SAFETY: Registered in `new`, must be removed before the observer is deallocated.
        unsafe {
            self.root_layer
                .removeObserver_forKeyPath(&self.observer, ns_string!("contentsScale"));
            self.root_layer
                .removeObserver_forKeyPath(&self.observer, ns_string!("bounds"));
        }
    }
}

impl<D: HasDisplayHandle, W: HasWindowHandle> SurfaceInterface<D, W> for CGImpl<D, W> {
    type Context = D;
    type Buffer<'a>
        = BufferImpl<'a, D, W>
    where
        Self: 'a;

    fn new(window_src: W, _display: &D) -> Result<Self, InitError<W>> {
        // `NSView`/`UIView` can only be accessed from the main thread.
        let _mtm = MainThreadMarker::new().ok_or(SoftBufferError::PlatformError(
            Some("can only access Core Graphics handles from the main thread".to_string()),
            None,
        ))?;

        let root_layer = match window_src.window_handle()?.as_raw() {
            RawWindowHandle::AppKit(handle) => {
                // SAFETY: The pointer came from `WindowHandle`, which ensures that the
                // `AppKitWindowHandle` contains a valid pointer to an `NSView`.
                //
                // We use `NSObject` here to avoid importing `objc2-app-kit`.
                let view: &NSObject = unsafe { handle.ns_view.cast().as_ref() };

                // Force the view to become layer backed
                let _: () = unsafe { msg_send![view, setWantsLayer: Bool::YES] };

                // SAFETY: `-[NSView layer]` returns an optional `CALayer`
                let layer: Option<Retained<CALayer>> = unsafe { msg_send![view, layer] };
                layer.expect("failed making the view layer-backed")
            }
            RawWindowHandle::UiKit(handle) => {
                // SAFETY: The pointer came from `WindowHandle`, which ensures that the
                // `UiKitWindowHandle` contains a valid pointer to an `UIView`.
                //
                // We use `NSObject` here to avoid importing `objc2-ui-kit`.
                let view: &NSObject = unsafe { handle.ui_view.cast().as_ref() };

                // SAFETY: `-[UIView layer]` returns `CALayer`
                let layer: Retained<CALayer> = unsafe { msg_send![view, layer] };
                layer
            }
            _ => return Err(InitError::Unsupported(window_src)),
        };

        // Add a sublayer, to avoid interfering with the root layer, since setting the contents of
        // e.g. a view-controlled layer is brittle.
        let layer = CALayer::new();
        root_layer.addSublayer(&layer);

        // Set the anchor point and geometry. Softbuffer's uses a coordinate system with the origin
        // in the top-left corner.
        //
        // NOTE: This doesn't really matter unless we start modifying the `position` of our layer
        // ourselves, but it's nice to have in place.
        layer.setAnchorPoint(CGPoint::new(0.0, 0.0));
        layer.setGeometryFlipped(true);

        // Do not use auto-resizing mask.
        //
        // This is done to work around a bug in macOS 14 and above, where views using auto layout
        // may end up setting fractional values as the bounds, and that in turn doesn't propagate
        // properly through the auto-resizing mask and with contents gravity.
        //
        // Instead, we keep the bounds of the layer in sync with the root layer using an observer,
        // see below.
        //
        // layer.setAutoresizingMask(kCALayerHeightSizable | kCALayerWidthSizable);

        let observer = Observer::new(&layer);
        // Observe changes to the root layer's bounds and scale factor, and apply them to our layer.
        //
        // The previous implementation updated the scale factor inside `resize`, but this works
        // poorly with transactions, and is generally inefficient. Instead, we update the scale
        // factor only when needed because the super layer's scale factor changed.
        //
        // Note that inherent in this is an explicit design decision: We control the `bounds` and
        // `contentsScale` of the layer directly, and instead let the `resize` call that the user
        // controls only be the size of the underlying buffer.
        //
        // SAFETY: Observer deregistered in `Drop` before the observer object is deallocated.
        unsafe {
            root_layer.addObserver_forKeyPath_options_context(
                &observer,
                ns_string!("contentsScale"),
                NSKeyValueObservingOptions::New | NSKeyValueObservingOptions::Initial,
                ptr::null_mut(),
            );
            root_layer.addObserver_forKeyPath_options_context(
                &observer,
                ns_string!("bounds"),
                NSKeyValueObservingOptions::New | NSKeyValueObservingOptions::Initial,
                ptr::null_mut(),
            );
        }

        // Set the content so that it is placed in the top-left corner if it does not have the same
        // size as the surface itself.
        //
        // TODO(madsmtm): Consider changing this to `kCAGravityResize` to stretch the content if
        // resized to something that doesn't fit, see #177.
        layer.setContentsGravity(unsafe { kCAGravityTopLeft });

        // As with the `CGImage` without alpha that was used before.
        layer.setOpaque(true);

        // Grab initial width and height from the layer (whose properties have just been initialized
        // by the observer using `NSKeyValueObservingOptionInitial`).
        let size = layer.bounds().size;
        let scale_factor = layer.contentsScale();
        let width = (size.width * scale_factor) as usize;
        let height = (size.height * scale_factor) as usize;

        Ok(Self {
            layer: SendCALayer(layer),
            root_layer: SendCALayer(root_layer),
            observer,
            pool: Vec::new(),
            unused: 0,
            frame: 0,
            width,
            height,
            _display: PhantomData,
            window_handle: window_src,
        })
    }

    #[inline]
    fn window(&self) -> &W {
        &self.window_handle
    }

    fn resize(&mut self, width: NonZeroU32, height: NonZeroU32) -> Result<(), SoftBufferError> {
        let (width, height) = (width.get() as usize, height.get() as usize);
        if (width, height) != (self.width, self.height) {
            (self.width, self.height) = (width, height);
            self.pool.clear();
        }
        Ok(())
    }

    fn buffer_mut(&mut self) -> Result<BufferImpl<'_, D, W>, SoftBufferError> {
        let shown = self.frame;
        let free = |s: &Shared| s.frame != shown || shown == 0;
        // The most recent surface that is neither on screen nor still read by the window server.
        let mut slot = (0..self.pool.len())
            .filter(|&i| free(&self.pool[i]) && !self.pool[i].in_use())
            .max_by_key(|&i| self.pool[i].frame);
        if slot.is_none() && self.pool.len() < 3 {
            self.pool.push(Shared::new(self.width, self.height)?);
            slot = Some(self.pool.len() - 1);
        }
        let slot = slot.unwrap_or_else(|| {
            (0..self.pool.len()).min_by_key(|&i| self.pool[i].frame).unwrap()
        });
        // The third surface is only for bursts: once it goes unused for a while, give it back.
        let spare = (0..self.pool.len())
            .find(|&i| i != slot && self.pool.len() == 3 && free(&self.pool[i]) && !self.pool[i].in_use());
        self.unused = if spare.is_some() { self.unused + 1 } else { 0 };
        let mut slot = slot;
        if let Some(i) = spare.filter(|_| self.unused > 8) {
            self.pool.remove(i);
            slot -= usize::from(i < slot);
            self.unused = 0;
        }
        let s = &mut self.pool[slot];
        let age = if s.frame == 0 { 0 } else { u8::try_from(shown + 1 - s.frame).unwrap_or(0) };
        s.frame = 0; // only presenting makes the contents valid again
        s.lock()?;
        Ok(BufferImpl { imp: self, slot, age })
    }
}

/// The pixels live in `IOSurface`s that the window server reads directly: with a `CGImage`, Core
/// Animation copied and color matched the whole window on the CPU for every frame.
#[derive(Debug)]
struct Shared {
    surface: NonNull<c_void>,
    /// The frame it was last presented in; 0 when its contents are not valid.
    frame: u64,
    locked: bool,
}

// SAFETY: `IOSurface` is thread safe; the pixels are only reached through `&mut CGImpl`.
unsafe impl Send for Shared {}
// SAFETY: Same as above.
unsafe impl Sync for Shared {}

#[link(name = "IOSurface", kind = "framework")]
extern "C" {
    static kIOSurfaceWidth: *const c_void;
    static kIOSurfaceHeight: *const c_void;
    static kIOSurfaceBytesPerElement: *const c_void;
    static kIOSurfacePixelFormat: *const c_void;
    static kIOSurfaceColorSpace: *const c_void;
    fn IOSurfaceCreate(properties: *const c_void) -> *mut c_void;
    fn IOSurfaceSetValue(surface: *mut c_void, key: *const c_void, value: *const c_void);
    fn IOSurfaceLock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceUnlock(surface: *mut c_void, options: u32, seed: *mut u32) -> i32;
    fn IOSurfaceGetBaseAddress(surface: *mut c_void) -> *mut c_void;
    fn IOSurfaceGetBytesPerRow(surface: *mut c_void) -> usize;
    fn IOSurfaceGetHeight(surface: *mut c_void) -> usize;
    fn IOSurfaceIsInUse(surface: *mut c_void) -> u8;
}
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    static kCGColorSpaceSRGB: *const c_void;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(object: *const c_void);
}

impl Shared {
    fn new(width: usize, height: usize) -> Result<Self, SoftBufferError> {
        let number = |n: usize| NSNumber::new_usize(n);
        // SAFETY: The keys are `CFString`s, toll-free bridged with `NSString`; the dictionary is
        // toll-free bridged with `CFDictionary`; the color space name is a valid property list.
        unsafe {
            let key = |k: *const c_void| &*k.cast::<NSString>();
            let properties = NSDictionary::<NSString, NSNumber>::from_slices(
                &[
                    key(kIOSurfaceWidth),
                    key(kIOSurfaceHeight),
                    key(kIOSurfaceBytesPerElement),
                    key(kIOSurfacePixelFormat),
                ],
                &[
                    &*number(width),
                    &*number(height),
                    &*number(4),
                    &*number(u32::from_be_bytes(*b"BGRA") as usize),
                ],
            );
            let surface = IOSurfaceCreate(Retained::as_ptr(&properties).cast());
            let surface = NonNull::new(surface).ok_or_else(|| {
                SoftBufferError::PlatformError(Some("failed creating an IOSurface".into()), None)
            })?;
            IOSurfaceSetValue(surface.as_ptr(), kIOSurfaceColorSpace, kCGColorSpaceSRGB);
            Ok(Self { surface, frame: 0, locked: false })
        }
    }

    fn in_use(&self) -> bool {
        // SAFETY: The surface is valid as long as `self`.
        unsafe { IOSurfaceIsInUse(self.surface.as_ptr()) != 0 }
    }

    fn lock(&mut self) -> Result<(), SoftBufferError> {
        if !self.locked {
            // SAFETY: As above.
            if unsafe { IOSurfaceLock(self.surface.as_ptr(), 0, ptr::null_mut()) } != 0 {
                return Err(SoftBufferError::PlatformError(Some("failed locking an IOSurface".into()), None));
            }
            self.locked = true;
        }
        Ok(())
    }

    fn unlock(&mut self) {
        if self.locked {
            // SAFETY: Locked above, with the same options.
            unsafe { IOSurfaceUnlock(self.surface.as_ptr(), 0, ptr::null_mut()) };
            self.locked = false;
        }
    }

    /// The pixels, and how many there are, padding at the end of the rows included.
    fn raw(&self) -> (*mut u32, usize) {
        debug_assert!(self.locked);
        let s = self.surface.as_ptr();
        // SAFETY: As above.
        unsafe { (IOSurfaceGetBaseAddress(s).cast(), IOSurfaceGetBytesPerRow(s) / 4 * IOSurfaceGetHeight(s)) }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        self.unlock();
        // SAFETY: Created in `new`, released once. The layer keeps its own reference.
        unsafe { CFRelease(self.surface.as_ptr()) }
    }
}

#[derive(Debug)]
pub struct BufferImpl<'a, D, W> {
    imp: &'a mut CGImpl<D, W>,
    slot: usize,
    age: u8,
}

impl<D, W> Drop for BufferImpl<'_, D, W> {
    fn drop(&mut self) {
        self.imp.pool[self.slot].unlock();
    }
}

impl<D: HasDisplayHandle, W: HasWindowHandle> BufferInterface for BufferImpl<'_, D, W> {
    fn width(&self) -> NonZeroU32 {
        NonZeroU32::new(self.imp.width as u32).unwrap()
    }

    fn height(&self) -> NonZeroU32 {
        NonZeroU32::new(self.imp.height as u32).unwrap()
    }

    #[inline]
    fn pixels(&self) -> &[u32] {
        let (p, n) = self.imp.pool[self.slot].raw();
        // SAFETY: Locked, zeroed by the kernel at creation, and only reachable through `self`.
        unsafe { std::slice::from_raw_parts(p, n) }
    }

    #[inline]
    fn pixels_mut(&mut self) -> &mut [u32] {
        let (p, n) = self.imp.pool[self.slot].raw();
        // SAFETY: As above.
        unsafe { std::slice::from_raw_parts_mut(p, n) }
    }

    fn age(&self) -> u8 {
        self.age
    }

    fn present(self) -> Result<(), SoftBufferError> {
        let imp = &mut *self.imp;
        imp.frame += 1;
        let s = &mut imp.pool[self.slot];
        s.unlock();
        s.frame = imp.frame;
        // The CALayer has a default action associated with a change in the layer contents, causing
        // a quarter second fade transition to happen every time a new buffer is applied. This can
        // be avoided by wrapping the operation in a transaction and disabling all actions.
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        // SAFETY: An `IOSurface` is a valid class for `contents`.
        unsafe { imp.layer.setContents(Some(&*s.surface.as_ptr().cast::<AnyObject>())) };
        CATransaction::commit();
        Ok(())
    }

    fn present_with_damage(self, _damage: &[Rect]) -> Result<(), SoftBufferError> {
        self.present()
    }
}

#[derive(Debug)]
struct SendCALayer(Retained<CALayer>);

// SAFETY: CALayer is dubiously thread safe, like most things in Core Animation.
// But since we make sure to do our changes within a CATransaction, it is
// _probably_ fine for us to use CALayer from different threads.
//
// See also:
// https://developer.apple.com/documentation/quartzcore/catransaction/1448267-lock?language=objc
// https://stackoverflow.com/questions/76250226/how-to-render-content-of-calayer-on-a-background-thread
unsafe impl Send for SendCALayer {}
// SAFETY: Same as above.
unsafe impl Sync for SendCALayer {}

impl Deref for SendCALayer {
    type Target = CALayer;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
