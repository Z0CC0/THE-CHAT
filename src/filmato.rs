//! LE GIF: per Telegram sono filmati corti senza suono. Un filo li legge coi decodificatori di Windows (Media Foundation),
//! un quadro per volta, e ricomincia finche' non lo si ferma: a GIF ferma non pesa niente. Le GIF vere le legge `image`.
//! I VIDEO: li suona il lettore di Windows (Media Engine), che pensa all'audio e al tempo; qui si copiano i suoi quadri.
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

use image::{AnimationDecoder, RgbaImage};
use windows::core::{implement, BSTR, HSTRING};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Imaging::{CLSID_WICImagingFactory, GUID_WICPixelFormat32bppBGR, IWICBitmap, IWICImagingFactory, WICBitmapCacheOnDemand};
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED};

/// Da' i quadri a `mostra`, al loro tempo, finche' `ferma` non e' vero. Falso se il file non si sa leggere.
pub fn suona(p: &Path, lato: u32, ferma: &Arc<AtomicBool>, mut mostra: impl FnMut(RgbaImage)) -> bool {
    let mut mostra = |q: RgbaImage| mostra(if q.width().max(q.height()) > lato { image::DynamicImage::from(q).thumbnail(lato, lato).into_rgba8() } else { q });
    let mut testa = [0u8; 4];
    let vera = std::fs::File::open(p).and_then(|mut f| std::io::Read::read_exact(&mut f, &mut testa)).is_ok() && &testa == b"GIF8";
    if vera { return gif(p, ferma, &mut mostra) }
    // SAFETY: COM e Media Foundation si aprono e si chiudono in questo filo, e i loro oggetti muoiono dentro `film`.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() { return false }
        let bene = MFStartup(MF_VERSION, MFSTARTUP_LITE).is_ok() && { let r = film(p, ferma, &mut mostra); let _ = MFShutdown(); r.unwrap_or(false) };
        CoUninitialize();
        bene
    }
}

/// Aspetta il tempo di un quadro, a passi corti: chi ferma non deve aspettare.
fn fino_a(quando: Instant, ferma: &AtomicBool) -> bool {
    while !ferma.load(Ordering::Relaxed) {
        let manca = quando.saturating_duration_since(Instant::now());
        if manca.is_zero() { return true }
        std::thread::sleep(manca.min(Duration::from_millis(50)));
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
            mostra(q.into_buffer());
        }
        if visti == 0 { return false }
        if !fino_a(quando, ferma) { return true }
    }
}

unsafe fn film(p: &Path, ferma: &AtomicBool, mostra: &mut dyn FnMut(RgbaImage)) -> windows::core::Result<bool> {
    const VIDEO: u32 = MF_SOURCE_READER_FIRST_VIDEO_STREAM.0 as u32;
    let mut scelte = None;
    unsafe { MFCreateAttributes(&mut scelte, 1)? };
    let Some(scelte) = scelte else { return Ok(false) };
    unsafe { scelte.SetUINT32(&MF_SOURCE_READER_ENABLE_VIDEO_PROCESSING, 1)? };
    loop {
        // si riapre a ogni giro: e' un file corto, e cosi' si riparte sempre dal primo quadro
        let l = unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(p), &scelte)? };
        let (largo, alto, passo) = unsafe {
            l.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, false)?;
            l.SetStreamSelection(VIDEO, true)?;
            let t = MFCreateMediaType()?;
            t.SetGUID(&MF_MT_MAJOR_TYPE, &MFMediaType_Video)?;
            t.SetGUID(&MF_MT_SUBTYPE, &MFVideoFormat_RGB32)?;
            l.SetCurrentMediaType(VIDEO, None, &t)?;
            let t = l.GetCurrentMediaType(VIDEO)?;
            let m = t.GetUINT64(&MF_MT_FRAME_SIZE)?;
            let largo = (m >> 32) as u32;
            (largo, m as u32, t.GetUINT32(&MF_MT_DEFAULT_STRIDE).map_or(largo as i32 * 4, |s| s as i32))
        };
        let (inizio, mut visti) = (Instant::now(), 0);
        loop {
            let (mut segni, mut tempo, mut q) = (0u32, 0i64, None);
            unsafe { l.ReadSample(VIDEO, 0, None, Some(&mut segni), Some(&mut tempo), Some(&mut q))? };
            if let Some(q) = q {
                if !fino_a(inizio + Duration::from_nanos(tempo.max(0) as u64 * 100), ferma) { return Ok(true) }
                if let Some(i) = unsafe { quadro(&q, largo, alto, passo)? } { visti += 1; mostra(i) }
            }
            if segni & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 { break }
            if ferma.load(Ordering::Relaxed) { return Ok(true) }
        }
        if visti == 0 { return Ok(false) }
        if !fino_a(Instant::now() + Duration::from_millis(30), ferma) { return Ok(true) }
    }
}

/// Da BGRX a RGBA. Un passo negativo vuol dire righe dal basso.
unsafe fn quadro(q: &IMFSample, largo: u32, alto: u32, passo: i32) -> windows::core::Result<Option<RgbaImage>> {
    let b = unsafe { q.ConvertToContiguousBuffer()? };
    let (mut dove, mut quanti) = (std::ptr::null_mut(), 0u32);
    unsafe { b.Lock(&mut dove, None, Some(&mut quanti))? };
    // SAFETY: fra Lock e Unlock il blocco e' lungo `quanti`.
    let dati = unsafe { std::slice::from_raw_parts(dove, quanti as usize) };
    let (riga, salto) = (largo as usize * 4, passo.unsigned_abs() as usize);
    let mut fuori = Vec::with_capacity(riga * alto as usize);
    let intero = riga > 0 && salto >= riga && dati.len() >= salto * (alto as usize).saturating_sub(1) + riga;
    if intero {
        for y in 0..alto as usize {
            let da = if passo < 0 { alto as usize - 1 - y } else { y } * salto;
            for x in dati[da..da + riga].chunks_exact(4) { fuori.extend([x[2], x[1], x[0], 255]) }
        }
    }
    unsafe { b.Unlock()? };
    Ok(if intero { RgbaImage::from_raw(largo, alto, fuori) } else { None })
}

/// Cio' che si chiede a un video che suona. `Evento` lo manda Windows.
pub enum Ordine { Pausa, Vai(f64), Muto(bool), Veloce(f64), Ferma, Evento(MF_MEDIA_ENGINE_EVENT) }

/// Dov'e' il video, in secondi.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Punto { pub tempo: f64, pub durata: f64, pub corre: bool }

#[implement(IMFMediaEngineNotify)]
struct Orecchio(mpsc::Sender<Ordine>);
impl IMFMediaEngineNotify_Impl for Orecchio_Impl {
    fn EventNotify(&self, evento: u32, _: usize, _: u32) -> windows::core::Result<()> { let _ = self.0.send(Ordine::Evento(MF_MEDIA_ENGINE_EVENT(evento as i32))); Ok(()) }
}

/// Suona un video finche' non arriva `Ferma`. `lato`: il massimo dei quadri. In pausa il filo dorme. Falso se Windows non lo sa leggere.
pub fn video(p: &Path, lato: u32, muto: bool, (manda, ordini): (mpsc::Sender<Ordine>, mpsc::Receiver<Ordine>), mut mostra: impl FnMut(Option<RgbaImage>, Punto)) -> bool {
    // SAFETY: come in `suona`: tutto nasce e muore in questo filo, e il lettore si chiude prima di Media Foundation.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() { return false }
        let bene = MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok() && {
            let r = lettore(manda).and_then(|l| { let r = guida(&l, p, lato, muto, &ordini, &mut mostra); let _ = l.Shutdown(); r });
            let _ = MFShutdown();
            r.unwrap_or(false)
        };
        CoUninitialize();
        bene
    }
}

unsafe fn lettore(manda: mpsc::Sender<Ordine>) -> windows::core::Result<IMFMediaEngine> {
    let orecchio: IMFMediaEngineNotify = Orecchio(manda).into();
    let mut a = None;
    unsafe {
        MFCreateAttributes(&mut a, 2)?;
        let a = a.ok_or_else(windows::core::Error::empty)?;
        a.SetUnknown(&MF_MEDIA_ENGINE_CALLBACK, &orecchio)?;
        a.SetUINT32(&MF_MEDIA_ENGINE_VIDEO_OUTPUT_FORMAT, DXGI_FORMAT_B8G8R8A8_UNORM.0 as u32)?;
        let f: IMFMediaEngineClassFactory = CoCreateInstance(&CLSID_MFMediaEngineClassFactory, None, CLSCTX_INPROC_SERVER)?;
        f.CreateInstance(0, &a)
    }
}

unsafe fn guida(l: &IMFMediaEngine, p: &Path, lato: u32, muto: bool, ordini: &mpsc::Receiver<Ordine>, mostra: &mut dyn FnMut(Option<RgbaImage>, Punto)) -> windows::core::Result<bool> {
    unsafe {
        l.SetMuted(muto)?;
        l.SetSource(&BSTR::from(p.to_string_lossy().as_ref()))?;
        l.Play()?;
        let mut tela: Option<(IWICBitmap, u32, u32)> = None;
        let (mut ultimo, mut detto) = (-1i64, Punto::default());
        // dopo un salto il quadro nuovo arriva un po' dopo, anche in pausa
        let mut desto = Instant::now() + Duration::from_secs(20);
        loop {
            let corre = !l.IsPaused().as_bool() && !l.IsEnded().as_bool();
            let mut o = ordini.recv_timeout(if corre || Instant::now() < desto { Duration::from_millis(8) } else { Duration::from_secs(3600) });
            let mut salto = None;
            loop {
                match o {
                    Ok(Ordine::Ferma) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(true),
                    Ok(Ordine::Pausa) if l.IsEnded().as_bool() => { l.SetCurrentTime(0.0)?; l.Play()? }
                    Ok(Ordine::Pausa) => if l.IsPaused().as_bool() { l.Play()? } else { l.Pause()? },
                    Ok(Ordine::Vai(dove)) => salto = Some(dove),
                    Ok(Ordine::Muto(m)) => l.SetMuted(m)?,
                    Ok(Ordine::Evento(MF_MEDIA_ENGINE_EVENT_ERROR)) => return Ok(false),
                    Ok(Ordine::Evento(MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA)) => {
                        if !l.HasVideo().as_bool() { return Ok(false) }
                        let (mut x, mut y) = (0, 0);
                        l.GetNativeVideoSize(Some(&mut x), Some(&mut y))?;
                        let scala = (lato as f64 / x.max(y).max(1) as f64).min(1.0);
                        let (x, y) = (((x as f64 * scala) as u32).max(1), ((y as f64 * scala) as u32).max(1));
                        let f: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
                        tela = Some((f.CreateBitmap(x, y, &GUID_WICPixelFormat32bppBGR, WICBitmapCacheOnDemand)?, x, y));
                    }
                    _ => {}
                }
                // di tanti salti (la barra trascinata) conta l'ultimo
                match ordini.try_recv() { Ok(x) => o = Ok(x), Err(_) => break }
            }
            let Some((tela, x, y)) = &tela else { if Instant::now() > desto { return Ok(false) } continue };
            if let Some(d) = salto { l.SetCurrentTime(d.clamp(0.0, 1.0) * l.GetDuration().max(0.0))?; desto = Instant::now() + Duration::from_secs(1) }
            let mut quadro = None;
            if let Ok(t) = l.OnVideoStreamTick() { if t != ultimo {
                l.TransferVideoFrame(tela, None, &RECT { left: 0, top: 0, right: *x as i32, bottom: *y as i32 }, Some(&MFARGB::default()))?;
                let mut b = vec![0u8; (x * y * 4) as usize];
                tela.CopyPixels(std::ptr::null(), x * 4, &mut b)?;
                for q in b.chunks_exact_mut(4) { q.swap(0, 2); q[3] = 255 }
                if ultimo < 0 { desto = Instant::now() }
                ultimo = t;
                quadro = RgbaImage::from_raw(*x, *y, b);
            } }
            let durata = l.GetDuration();
            let punto = Punto { tempo: l.GetCurrentTime(), durata: if durata.is_finite() { durata } else { 0.0 }, corre: !l.IsPaused().as_bool() && !l.IsEnded().as_bool() };
            if quadro.is_some() || punto.corre != detto.corre || (punto.tempo - detto.tempo).abs() > 0.2 { detto = punto; mostra(quadro, punto) }
        }
    }
}

/// Suona un audio fino in fondo, o finche' non arriva `Ferma`. In pausa il filo dorme. Falso se Windows non lo sa leggere.
pub fn audio(p: &Path, veloce: f64, muto: bool, (manda, ordini): (mpsc::Sender<Ordine>, mpsc::Receiver<Ordine>), mut mostra: impl FnMut(Punto)) -> bool {
    // SAFETY: come in `video`.
    unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() { return false }
        let bene = MFStartup(MF_VERSION, MFSTARTUP_FULL).is_ok() && {
            let r = lettore(manda).and_then(|l| { let r = ascolta(&l, p, veloce, muto, &ordini, &mut mostra); let _ = l.Shutdown(); r });
            let _ = MFShutdown();
            r.unwrap_or(false)
        };
        CoUninitialize();
        bene
    }
}

unsafe fn ascolta(l: &IMFMediaEngine, p: &Path, veloce: f64, muto: bool, ordini: &mpsc::Receiver<Ordine>, mostra: &mut dyn FnMut(Punto)) -> windows::core::Result<bool> {
    unsafe {
        l.SetMuted(muto)?;
        l.SetDefaultPlaybackRate(veloce)?;
        l.SetSource(&BSTR::from(p.to_string_lossy().as_ref()))?;
        l.Play()?;
        let (inizio, mut pronto, mut corre) = (Instant::now(), false, true);
        loop {
            match ordini.recv_timeout(if corre { Duration::from_millis(100) } else { Duration::from_secs(3600) }) {
                Ok(Ordine::Ferma) | Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(true),
                Ok(Ordine::Pausa) => if l.IsPaused().as_bool() { l.Play()? } else { l.Pause()? },
                Ok(Ordine::Vai(dove)) => {
                    // della barra trascinata conta l'ultimo punto; il resto, se c'e', viene subito dopo
                    let durata = l.GetDuration();
                    if durata.is_finite() { l.SetCurrentTime(dove.clamp(0.0, 1.0) * durata)? }
                }
                Ok(Ordine::Veloce(v)) => { l.SetDefaultPlaybackRate(v)?; l.SetPlaybackRate(v)? }
                Ok(Ordine::Evento(MF_MEDIA_ENGINE_EVENT_ERROR)) => return Ok(false),
                Ok(Ordine::Evento(MF_MEDIA_ENGINE_EVENT_LOADEDMETADATA)) => { if !l.HasAudio().as_bool() { return Ok(false) } l.SetPlaybackRate(veloce)?; pronto = true }
                _ => {}
            }
            if l.IsEnded().as_bool() { return Ok(true) }
            if !pronto { if inizio.elapsed() > Duration::from_secs(20) { return Ok(false) } continue }
            corre = !l.IsPaused().as_bool();
            let durata = l.GetDuration();
            mostra(Punto { tempo: l.GetCurrentTime(), durata: if durata.is_finite() { durata } else { 0.0 }, corre });
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn una_gif_gira_e_si_ferma() {
        let p = std::env::temp_dir().join(format!("the-chat-{}.gif", std::process::id()));
        let mut e = image::codecs::gif::GifEncoder::new(std::fs::File::create(&p).unwrap());
        e.encode_frames((0..3u8).map(|i| image::Frame::from_parts(RgbaImage::from_pixel(20, 10, image::Rgba([i * 90, 0, 0, 255])), 0, 0, image::Delay::from_numer_denom_ms(20, 1)))).unwrap();
        drop(e);
        let (ferma, mut visti) = (Arc::new(AtomicBool::new(false)), Vec::new());
        let f = ferma.clone();
        assert!(suona(&p, 10, &ferma, |q| { visti.push((q.width(), q.height())); if visti.len() == 5 { f.store(true, Ordering::Relaxed) } }));
        assert_eq!(visti, [(10, 5); 5], "ricomincia, e rimpicciolisce");
        std::fs::write(&p, "non e' un filmato").unwrap();
        assert!(!suona(&p, 10, &Arc::default(), |_| {}));
        let _ = std::fs::remove_file(p);
    }
}
