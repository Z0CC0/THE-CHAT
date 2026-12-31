//! LE GIF E I VIDEO sul Mac. Per Telegram le gif sono filmati corti senza suono: quelli e i video li legge AVFoundation (`mac.m`),
//! quelle vere le legge `image`. Come `filmato.rs`.
use std::ffi::{c_char, c_int, c_void, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use image::{AnimationDecoder, RgbaImage};

extern "C" {
    fn mac_filmato(p: *const c_char, lato: c_int, muto: bool, gira: bool, largo: *mut c_int, alto: *mut c_int) -> *mut c_void;
    fn mac_audio(p: *const c_char, veloce: f64, muto: bool) -> *mut c_void;
    fn mac_filmato_finito(f: *mut c_void) -> bool;
    fn mac_filmato_quadro(f: *mut c_void, dove: *mut u8) -> bool;
    fn mac_filmato_punto(f: *mut c_void, tempo: *mut f64, durata: *mut f64, corre: *mut bool) -> bool;
    fn mac_filmato_ordine(f: *mut c_void, cosa: c_int, q: f64);
    fn mac_filmato_via(f: *mut c_void);
}

/// Per le prove: quanti quadri sono arrivati dall'ultimo filmato aperto, e se e' muto.
pub static QUADRI: AtomicUsize = AtomicUsize::new(0);
pub static MUTO: AtomicBool = AtomicBool::new(false);

/// Ogni quanto si guarda se c'e' un quadro nuovo.
const PASSO: Duration = Duration::from_millis(12);

struct Lettore { f: *mut c_void, largo: u32, alto: u32 }
impl Lettore {
    fn apri(p: &Path, lato: u32, muto: bool, gira: bool) -> Option<Lettore> {
        let (p, mut l, mut a) = (CString::new(p.as_os_str().as_bytes()).ok()?, 0, 0);
        QUADRI.store(0, Ordering::Relaxed);
        MUTO.store(muto, Ordering::Relaxed);
        let f = unsafe { mac_filmato(p.as_ptr(), lato as c_int, muto, gira, &mut l, &mut a) };
        (!f.is_null()).then_some(Lettore { f, largo: l as u32, alto: a as u32 })
    }
    fn audio(p: &Path, veloce: f64, muto: bool) -> Option<Lettore> {
        let p = CString::new(p.as_os_str().as_bytes()).ok()?;
        let f = unsafe { mac_audio(p.as_ptr(), veloce, muto) };
        (!f.is_null()).then_some(Lettore { f, largo: 0, alto: 0 })
    }
    /// Il quadro di adesso, se e' nuovo. `posto` si riusa: di solito il quadro nuovo non c'e'.
    fn quadro(&self, posto: &mut Vec<u8>) -> Option<RgbaImage> {
        posto.resize(self.largo as usize * self.alto as usize * 4, 0);
        if !unsafe { mac_filmato_quadro(self.f, posto.as_mut_ptr()) } { return None }
        QUADRI.fetch_add(1, Ordering::Relaxed);
        RgbaImage::from_raw(self.largo, self.alto, std::mem::take(posto))
    }
    fn punto(&self) -> Option<Punto> {
        let mut p = Punto::default();
        unsafe { mac_filmato_punto(self.f, &mut p.tempo, &mut p.durata, &mut p.corre) }.then_some(p)
    }
    fn ordine(&self, cosa: c_int, q: f64) { unsafe { mac_filmato_ordine(self.f, cosa, q) } }
}
impl Drop for Lettore { fn drop(&mut self) { unsafe { mac_filmato_via(self.f) } } }

/// Senza la finestra davanti una gif non gira, e non pesa.
fn davanti() -> bool { crate::sistema::in_primo_piano() || crate::prove::in_prova() }

/// Fa girare una gif finche' non la si ferma. Falso se non si sa leggere.
pub fn suona(p: &Path, lato: u32, ferma: &Arc<AtomicBool>, mut mostra: impl FnMut(RgbaImage)) -> bool {
    let mut testa = [0u8; 4];
    if std::fs::File::open(p).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut testa)).is_ok() && &testa == b"GIF8" {
        return gif(p, ferma, &mut |q: RgbaImage| mostra(if q.width().max(q.height()) > lato { image::DynamicImage::from(q).thumbnail(lato, lato).into_rgba8() } else { q }));
    }
    let Some(l) = Lettore::apri(p, lato, true, true) else { return false };
    let (mut corre, mut posto, mut giro) = (true, Vec::new(), 0u32);
    while !ferma.load(Ordering::Relaxed) {
        if davanti() != corre { corre = !corre; l.ordine(if corre { 4 } else { 3 }, 0.0) }
        if !corre { std::thread::sleep(Duration::from_millis(150)); continue }
        if let Some(q) = l.quadro(&mut posto) { mostra(q) }
        giro = giro.wrapping_add(1);
        if giro % 64 == 0 && l.punto().is_none() { return false }
        std::thread::sleep(PASSO);
    }
    true
}

/// Aspetta il tempo di un quadro, a passi corti: chi ferma non deve aspettare.
fn fino_a(quando: Instant, ferma: &AtomicBool) -> bool {
    while !ferma.load(Ordering::Relaxed) {
        let manca = quando.saturating_duration_since(Instant::now());
        if manca.is_zero() && davanti() { return true }
        std::thread::sleep(if manca.is_zero() { Duration::from_millis(150) } else { manca.min(Duration::from_millis(50)) });
    }
    false
}

fn gif(p: &Path, ferma: &AtomicBool, mostra: &mut dyn FnMut(RgbaImage)) -> bool {
    loop {
        let Some(d) = std::fs::File::open(p).ok().and_then(|f| image::codecs::gif::GifDecoder::new(std::io::BufReader::new(f)).ok()) else { return false };
        let (mut quando, mut visti) = (Instant::now(), 0);
        for q in d.into_frames() {
            let Ok(q) = q else { break };
            let (num, den) = q.delay().numer_denom_ms();
            if !fino_a(quando, ferma) { return true }
            // sotto i 20 ms i programmi la mostrano a 100
            let ms = num / den.max(1);
            quando = Instant::now() + Duration::from_millis(if ms < 20 { 100 } else { ms as u64 });
            visti += 1;
            QUADRI.fetch_add(1, Ordering::Relaxed);
            mostra(q.into_buffer());
        }
        if visti == 0 { return false }
        if !fino_a(quando, ferma) { return true }
    }
}

/// Cio' che si chiede a un video che suona.
pub enum Ordine { Pausa, Vai(f64), Muto(bool), Veloce(f64), Ferma }

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Punto { pub tempo: f64, pub durata: f64, pub corre: bool }

/// Un video nel visore, col suono, finche' non arriva `Ferma`. Falso se non si sa leggere.
pub fn video(p: &Path, lato: u32, muto: bool, (_, ordini): (mpsc::Sender<Ordine>, mpsc::Receiver<Ordine>), mut mostra: impl FnMut(Option<RgbaImage>, Punto)) -> bool {
    let Some(l) = Lettore::apri(p, lato, muto, false) else { return false };
    let (mut detto, mut posto, mut desto) = (Punto::default(), Vec::new(), Instant::now() + Duration::from_secs(1));
    loop {
        // fermo si dorme, ma dopo un ordine il quadro nuovo ci mette un attimo
        let mut o = ordini.recv_timeout(if detto.corre || Instant::now() < desto { PASSO } else { Duration::from_secs(3600) });
        let mut salto = None;
        loop {
            match o {
                Ok(Ordine::Ferma) | Err(mpsc::RecvTimeoutError::Disconnected) => return true,
                Ok(Ordine::Pausa) => l.ordine(0, 0.0),
                Ok(Ordine::Vai(dove)) => salto = Some(dove),
                Ok(Ordine::Muto(m)) => { MUTO.store(m || crate::prove::in_prova(), Ordering::Relaxed); l.ordine(2, f64::from(u8::from(m || crate::prove::in_prova()))) }
                Ok(Ordine::Veloce(v)) => l.ordine(5, v),
                Err(mpsc::RecvTimeoutError::Timeout) => break,
            }
            desto = Instant::now() + Duration::from_secs(1);
            o = ordini.try_recv().map_err(|_| mpsc::RecvTimeoutError::Timeout);
        }
        // trascinando ne arrivano tanti: conta l'ultimo
        if let Some(dove) = salto { l.ordine(1, dove) }
        let quadro = l.quadro(&mut posto);
        let Some(punto) = l.punto() else { return false };
        if quadro.is_some() || punto.corre != detto.corre || (punto.tempo - detto.tempo).abs() > 0.2 { detto = punto; mostra(quadro, punto) }
    }
}

/// Suona un audio fino in fondo, o finche' non arriva `Ferma`. In pausa il filo dorme. Falso se macOS non lo sa leggere.
pub fn audio(p: &Path, veloce: f64, muto: bool, (_, ordini): (mpsc::Sender<Ordine>, mpsc::Receiver<Ordine>), mut mostra: impl FnMut(Punto)) -> bool {
    let Some(l) = Lettore::audio(p, veloce, muto) else { return false };
    let mut desto = Instant::now() + Duration::from_secs(1);
    let mut corre = true;
    loop {
        let mut salto = None;
        let mut o = ordini.recv_timeout(if corre || Instant::now() < desto { Duration::from_millis(100) } else { Duration::from_secs(3600) });
        loop {
            match o {
                Ok(Ordine::Ferma) | Err(mpsc::RecvTimeoutError::Disconnected) => return true,
                Ok(Ordine::Pausa) => l.ordine(0, 0.0),
                Ok(Ordine::Vai(dove)) => salto = Some(dove),
                Ok(Ordine::Veloce(v)) => l.ordine(5, v),
                Ok(Ordine::Muto(m)) => l.ordine(2, f64::from(u8::from(m || crate::prove::in_prova()))),
                Err(mpsc::RecvTimeoutError::Timeout) => break,
            }
            // dopo un ordine il punto nuovo ci mette un attimo
            desto = Instant::now() + Duration::from_secs(1);
            o = ordini.try_recv().map_err(|_| mpsc::RecvTimeoutError::Timeout);
        }
        // trascinando ne arrivano tanti: conta l'ultimo
        if let Some(dove) = salto { l.ordine(1, dove) }
        if unsafe { mac_filmato_finito(l.f) } { return true }
        let Some(punto) = l.punto() else { return false };
        corre = punto.corre;
        mostra(punto);
    }
}
