// IL FINTO DISCORD di `prove/discord.py`: un'altra app con una finestra normale, fuori dallo schermo. Scrive dov'e' ogni volta che cambia.
#import <AppKit/AppKit.h>
#include <dlfcn.h>
@interface Sua : NSWindow @end
@implementation Sua
- (NSRect)constrainFrameRect:(NSRect)r toScreen:(NSScreen *)s { return r; }
@end
/// Il visore delle foto: se e' aperto, ogni volta che la finestra si ridispone la libreria del tema lo dice all'incasso.
static BOOL visore;
@interface Delegata : NSObject <NSWindowDelegate> @end
@implementation Delegata
- (void)windowDidBecomeKey:(NSNotification *)n { void (*visto)(void) = dlsym(RTLD_DEFAULT, "thechat_visore"); if (visore && visto) visto(); }
@end
/// Dove stanno il rosso e il verde in una foto: sinistra, alto, destra, basso.
static void colori(const char *p) {
    NSBitmapImageRep *b = [NSBitmapImageRep imageRepWithData:[NSData dataWithContentsOfFile:@(p)]];
    size_t l = CGImageGetWidth(b.CGImage), a = CGImageGetHeight(b.CGImage);
    unsigned char *x = calloc(l * a, 4);
    CGContextRef c = CGBitmapContextCreate(x, l, a, 8, l * 4, CGColorSpaceCreateWithName(kCGColorSpaceSRGB), (CGBitmapInfo)kCGImageAlphaPremultipliedLast);
    CGContextDrawImage(c, CGRectMake(0, 0, l, a), b.CGImage);
    double k = l / 1280.0;
    for (int q = 0; q < 2; q++) {
        size_t s = l, d = 0, su = a, giu = 0;
        for (size_t j = 0; j < a; j++) for (size_t i = 0; i < l; i++) { unsigned char *e = x + (j * l + i) * 4; if (e[q] > 200 && e[1 - q] < 60 && e[2] < 60) { s = MIN(s, i); d = MAX(d, i + 1); su = MIN(su, j); giu = MAX(giu, j + 1); } }
        printf("%.0f,%.0f,%.0f,%.0f\n", s / k, su / k, d / k, giu / k);
    }
}
int main(int quanti, char **v) {
    @autoreleasepool {
        if (quanti > 2 && !strcmp(v[1], "colori")) { colori(v[2]); return 0; }
        if (quanti > 2 && !strcmp(v[1], "ordine")) {   // i processi dati, dalla finestra piu' davanti
            for (NSDictionary *d in CFBridgingRelease(CGWindowListCopyWindowInfo(kCGWindowListOptionOnScreenOnly, 0))) for (int i = 2; i < quanti; i++) if ([d[(id)kCGWindowOwnerPID] intValue] == atoi(v[i])) printf("%d", i - 1);
            return 0;
        }
        if (quanti > 2 && !strcmp(v[1], "politica")) { printf("%ld\n", (long)[NSRunningApplication runningApplicationWithProcessIdentifier:atoi(v[2])].activationPolicy); return 0; }
        NSApplication.sharedApplication.activationPolicy = NSApplicationActivationPolicyAccessory;
        Sua *f = [[Sua alloc] initWithContentRect:NSMakeRect(-9000, 200, 940, 560) styleMask:NSWindowStyleMaskTitled | NSWindowStyleMaskClosable | NSWindowStyleMaskMiniaturizable | NSWindowStyleMaskResizable | NSWindowStyleMaskFullSizeContentView backing:NSBackingStoreBuffered defer:NO];
        f.releasedWhenClosed = NO;
        static Delegata *delegata; delegata = [Delegata new]; f.delegate = delegata;
        f.minSize = NSMakeSize(quanti > 1 ? atof(v[1]) : 940, 500);
        f.backgroundColor = NSColor.blueColor;
        // con l'incasso: vuole stare nel Dock, come quello vero, e ha un quadrato rosso in alto a destra e uno verde in basso a sinistra
        if (getenv("THECHAT_INCASSO_PROVA")) {
            [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
            NSView *v = f.contentView;
            v.wantsLayer = YES;
            v.layer.backgroundColor = NSColor.blueColor.CGColor;
            NSSize z = v.frame.size;
            NSView *(^quadrato)(NSRect, NSColor *, NSAutoresizingMaskOptions) = ^(NSRect r, NSColor *c, NSAutoresizingMaskOptions m) { NSView *q = [[NSView alloc] initWithFrame:r]; q.wantsLayer = YES; q.layer.backgroundColor = c.CGColor; q.autoresizingMask = m; [v addSubview:q]; return q; };
            quadrato(NSMakeRect(z.width - 200, z.height - 100, 200, 100), [NSColor colorWithSRGBRed:1 green:0 blue:0 alpha:1], NSViewMinXMargin | NSViewMinYMargin);
            quadrato(NSMakeRect(0, 0, 100, 150), [NSColor colorWithSRGBRed:0 green:1 blue:0 alpha:1], NSViewMaxXMargin | NSViewMaxYMargin);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC), dispatch_get_main_queue(), ^{ NSApp.dockTile.badgeLabel = @"3"; fprintf(stderr, "politica=%ld\n", (long)NSApp.activationPolicy); });
        }
        // mostrandola macOS la riporterebbe sullo schermo: nasce invisibile e si sposta dopo
        f.alphaValue = 0;
        [f orderWindow:NSWindowBelow relativeTo:0];
        [f setFrameOrigin:NSMakePoint(-9000, 200)];
        f.alphaValue = f.frame.origin.x < -5000;
        void (^dice)(void) = ^{ NSRect r = f.frame; printf("%.0f,%.0f,%.0f,%.0f\n", r.origin.x, r.origin.y, r.size.width, r.size.height); fflush(stdout); };
        for (NSNotificationName n in @[NSWindowDidMoveNotification, NSWindowDidResizeNotification]) [NSNotificationCenter.defaultCenter addObserverForName:n object:f queue:nil usingBlock:^(NSNotification *x) { dice(); }];
        dice();
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 60 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{ exit(0); });
        dispatch_async(dispatch_get_global_queue(0, 0), ^{ char l[40]; while (fgets(l, 40, stdin)) {
            // «foto» apre il visore, «via» lo chiude con un tasto, «tasto» ne preme uno che non lo chiude
            BOOL foto = !strncmp(l, "foto", 4), via = !strncmp(l, "via", 3), tasto = !strncmp(l, "tasto", 5);
            dispatch_async(dispatch_get_main_queue(), ^{
                if (foto) { visore = YES; [f.delegate windowDidBecomeKey:[NSNotification notificationWithName:NSWindowDidBecomeKeyNotification object:f]]; }
                else if (via || tasto) { visore = visore && !via; [NSApp postEvent:[NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:0 timestamp:0 windowNumber:f.windowNumber context:nil characters:@"\x1b" charactersIgnoringModifiers:@"\x1b" isARepeat:NO keyCode:53] atStart:NO]; }
                else [f orderFrontRegardless];
            });
        } });
        [NSApp run];
    }
}
