//! IL MICROFONO: un filo prende il suono da Windows (WASAPI) e lo scrive subito come vocale. Acceso solo mentre si registra.
//! PROVE: con `--gesti` il microfono vero non si apre mai; `THECHAT_MICROFONO` (un WAV a 48 kHz, un canale) fa le sue veci.
use std::path::Path;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use the_chat::vocale::{self, Scrittore, HZ};
use windows::Win32::Foundation::E_ACCESSDENIED;
use windows::Win32::Media::Audio::*;
use the_chat::lingua::tr;
use the_chat::trf;
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED};

/// Come finisce una registrazione.
#[derive(Clone, Copy, PartialEq)]
pub enum Fine { Tieni, Butta }

/// Registra in `p` finche' non arriva una `Fine`. `dice`: quanti secondi, e quanto e' forte il suono (da 0 a 1).
/// Dice se c'e' un vocale da mandare. Se il microfono si stacca a meta', tiene cio' che ha e aspetta.
pub fn registra(p: &Path, ordini: &mpsc::Receiver<Fine>, mut dice: impl FnMut(f64, f32)) -> Result<bool, String> {
    let mut s = Scrittore::nuovo(p).map_err(|e| trf!("Non riesco a registrare: {}", e))?;
    let esito = prendi(ordini, &mut |suono| {
        let forte = suono.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) as f32 / 32768.0;
        s.metti(suono)?;
        dice(s.secondi(), forte);
        Ok(())
    });
    let fine = match esito {
        Ok(f) => f,
        // qualcosa c'e' gia': decide la persona
        Err(_) if s.secondi() >= 1.0 => ordini.recv().unwrap_or(Fine::Butta),
        Err(e) => { drop(s); let _ = std::fs::remove_file(p); return Err(e) }
    };
    // un tocco per sbaglio non e' un vocale
    let buono = fine == Fine::Tieni && s.secondi() >= 0.5;
    let chiuso = if buono { s.fine() } else { drop(s); Ok(()) };
    if !buono || chiuso.is_err() { let _ = std::fs::remove_file(p); }
    chiuso.map(|_| buono).map_err(|e| trf!("Non riesco a salvare il vocale: {}", e))
}

type Metti<'a> = &'a mut dyn FnMut(&[i16]) -> Result<(), String>;

fn prendi(ordini: &mpsc::Receiver<Fine>, metti: Metti) -> Result<Fine, String> {
    if let Some(w) = std::env::var_os("THECHAT_MICROFONO") { return finto(Path::new(&w), ordini, metti) }
    if crate::prove::in_prova() { return Err(tr("Non trovo un microfono.").into()) }
    // SAFETY: COM si apre e si chiude in questo filo, e i suoi oggetti muoiono dentro `vero`.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok().map_err(|e| e.message())?;
        let r = vero(ordini, metti);
        CoUninitialize();
        r
    }
}

fn finto(w: &Path, ordini: &mpsc::Receiver<Fine>, metti: Metti) -> Result<Fine, String> {
    let suono = vocale::campioni(w).ok_or(tr("Non trovo un microfono."))?;
    let inizio = Instant::now();
    for (i, x) in suono.chunks(HZ as usize / 50).enumerate() {
        let quando = inizio + Duration::from_millis(20 * i as u64);
        if let Ok(f) = ordini.recv_timeout(quando.saturating_duration_since(Instant::now())) { return Ok(f) }
        metti(x)?;
    }
    Err(tr("Il microfono si è staccato.").into())
}

unsafe fn vero(ordini: &mpsc::Receiver<Fine>, metti: Metti) -> Result<Fine, String> {
    let detto = |e: windows::core::Error| if e.code() == E_ACCESSDENIED { tr("Windows non lascia usare il microfono: si permette da Impostazioni, Privacy e sicurezza, Microfono.").to_string() } else { trf!("Il microfono non risponde: {}", e.message()) };
    unsafe {
        let tutti: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(detto)?;
        let quale = tutti.GetDefaultAudioEndpoint(eCapture, eConsole).map_err(|_| tr("Non trovo un microfono."))?;
        let c: IAudioClient = quale.Activate(CLSCTX_ALL, None).map_err(detto)?;
        let forma = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: HZ, nAvgBytesPerSec: HZ * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        // mezzo secondo di scorta, e Windows converte nella nostra forma
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 5_000_000, 0, &forma, None).map_err(detto)?;
        let presa: IAudioCaptureClient = c.GetService().map_err(detto)?;
        c.Start().map_err(detto)?;
        let mut pezzo = Vec::<i16>::new();
        let esito = loop {
            let fine = match ordini.recv_timeout(Duration::from_millis(40)) { Ok(f) => Some(f), Err(mpsc::RecvTimeoutError::Disconnected) => Some(Fine::Butta), Err(_) => None };
            pezzo.clear();
            let letto = (|| -> windows::core::Result<()> {
                while presa.GetNextPacketSize()? > 0 {
                    let (mut dove, mut quanti, mut segni) = (std::ptr::null_mut(), 0u32, 0u32);
                    presa.GetBuffer(&mut dove, &mut quanti, &mut segni, None, None)?;
                    // SAFETY: fino a ReleaseBuffer il blocco ha `quanti` campioni da 16 bit.
                    if segni & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || dove.is_null() { pezzo.resize(pezzo.len() + quanti as usize, 0) } else { pezzo.extend_from_slice(std::slice::from_raw_parts(dove as *const i16, quanti as usize)) }
                    presa.ReleaseBuffer(quanti)?;
                }
                Ok(())
            })();
            if !pezzo.is_empty() { if let Err(e) = metti(&pezzo) { break Err(e) } }
            if let Some(f) = fine { break Ok(f) }
            if let Err(e) = letto { break Err(detto(e)) }
        };
        let _ = c.Stop();
        esito
    }
}
