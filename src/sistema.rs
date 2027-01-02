//! CIO' CHE LA FINESTRA CHIEDE A WINDOWS: angoli, primo piano, una finestra sola, scelta di un file, avvio del motore.
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::ComponentHandle;
use windows::core::{w, HSTRING};
use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS, HGLOBAL, HWND};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
use windows::Win32::System::DataExchange::{CloseClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard, RegisterClipboardFormatW};
use windows::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::Shell::{DragQueryFileW, FileOpenDialog, FileSaveDialog, IFileOpenDialog, IFileSaveDialog, HDROP, ShellExecuteW, SIGDN_FILESYSPATH};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow, GetWindowThreadProcessId, SetForegroundWindow, ShowWindow, EVENT_SYSTEM_FOREGROUND, SW_RESTORE, SW_SHOWNORMAL, WINEVENT_OUTOFCONTEXT};

use crate::{Copiato, Principale};

const SENZA_CONSOLE: u32 = 0x0800_0000;
/// Il titolo della finestra, come in `ui/principale.slint`: le due edizioni si possono tenere aperte insieme.
const NOME: windows::core::PCWSTR = if cfg!(feature = "discord") { w!("THE CHAT with Discord") } else { w!("THE CHAT") };
const UNICA: windows::core::PCWSTR = if cfg!(feature = "discord") { w!("Local\\THE CHAT with Discord finestra") } else { w!("Local\\THE CHAT finestra") };

/// Gli angoli tondi di Windows 11, come THE QUANT: a una finestra senza cornice vanno chiesti.
pub fn angoli_tondi(ui: &Principale) {
    // SAFETY: la finestra e' viva; il valore vale per tutta la chiamata.
    if let Some(f) = finestra(ui) { unsafe { let _ = DwmSetWindowAttribute(f, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND as *const _ as *const _, 4); } }
}
/// La finestra per Windows, appena c'e'.
pub fn finestra(ui: &Principale) -> Option<HWND> {
    let manico = ui.window().window_handle();
    let h = manico.window_handle().ok()?;
    if let RawWindowHandle::Win32(h) = h.as_raw() { Some(HWND(h.hwnd.get() as *mut _)) } else { None }
}

/// Chiama `fai` ogni volta che cambia la finestra in primo piano: cosi' non si deve chiedere di continuo.
/// Da chiamare una volta, nel filo dell'interfaccia: `fai` gira li'.
pub fn al_cambio_di_finestra(fai: fn()) {
    static FAI: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();
    unsafe extern "system" fn cambiata(_: HWINEVENTHOOK, _: u32, _: HWND, _: i32, _: i32, _: u32, _: u32) { if let Some(f) = FAI.get() { f() } }
    if FAI.set(fai).is_err() { return }
    // SAFETY: la funzione vale per sempre; l'ascolto finisce col processo.
    unsafe { SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, None, Some(cambiata), 0, 0, WINEVENT_OUTOFCONTEXT) };
}

pub fn in_primo_piano() -> bool {
    let mut p = 0;
    // SAFETY: una finestra nulla lascia `p` a zero.
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut p)); p == GetCurrentProcessId() }
}

static MUTEX: std::sync::atomic::AtomicIsize = std::sync::atomic::AtomicIsize::new(0);
/// Questa finestra sta finendo: da adesso se ne puo' aprire un'altra.
#[cfg(feature = "discord")]
pub fn cedi(f: HWND) {
    // SAFETY: il mutex e' nostro e si chiude una volta sola; la finestra e' di questo filo.
    unsafe {
        let _ = windows::Win32::UI::WindowsAndMessaging::SetWindowTextW(f, w!(""));
        let m = MUTEX.swap(0, std::sync::atomic::Ordering::Relaxed);
        if m != 0 { let _ = windows::Win32::Foundation::CloseHandle(windows::Win32::Foundation::HANDLE(m as *mut _)); }
    }
}

/// Vero se questa e' la prima finestra; altrimenti porta davanti quella che c'e'.
pub fn unica() -> bool {
    // SAFETY: il nome vale per sempre; il mutex resta aperto finche' vive il processo.
    unsafe {
        let Ok(m) = CreateMutexW(None, false, UNICA) else { return true };
        if GetLastError() != ERROR_ALREADY_EXISTS { MUTEX.store(m.0 as isize, std::sync::atomic::Ordering::Relaxed); return true }
        if let Ok(h) = FindWindowW(None, NOME) { let _ = ShowWindow(h, SW_RESTORE); let _ = SetForegroundWindow(h); }
        false
    }
}

/// Il motore accanto a questo programma, senza finestra di console. Sa di essere nato da qui: si spegne con la finestra.
pub fn avvia_motore() {
    let exe = std::env::current_exe().unwrap_or_default().with_file_name("thechat-engine.exe");
    let _ = Command::new(exe).env("THECHAT_FINESTRA", "1").creation_flags(SENZA_CONSOLE).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
}

/// Il dialogo di Windows per scegliere un file. Da un filo suo: resta aperto finche' la persona sceglie.
pub fn scegli_file() -> Option<String> {
    // SAFETY: COM si apre e si chiude in questo filo; il testo si copia prima di liberarlo.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let scelto = (|| -> windows::core::Result<String> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            d.Show(FindWindowW(None, NOME).ok())?;
            let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let t = p.to_string()?;
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(t)
        })();
        CoUninitialize();
        scelto.ok()
    }
}

/// Cio' che e' stato copiato. Un file vince su tutto; il testo vince sull'immagine: Word ed Excel danno tutti e due.
pub fn copiato() -> Copiato {
    const DIB: u32 = 8;
    const TESTO: u32 = 13;
    const FILE: u32 = 15;
    // SAFETY: gli appunti si chiudono sempre; cio' che danno resta loro, e si copia prima di chiuderli.
    unsafe {
        // un altro programma puo' tenerli aperti per un attimo
        if !(0..10).any(|i| { if i > 0 { std::thread::sleep(std::time::Duration::from_millis(10)) } OpenClipboard(None).is_ok() }) { return Copiato::Altro }
        let c_e = |f: u32| IsClipboardFormatAvailable(f).is_ok();
        let dati = |f: u32| -> Option<Vec<u8>> {
            let h = HGLOBAL(GetClipboardData(f).ok()?.0);
            let p = GlobalLock(h) as *const u8;
            if p.is_null() { return None }
            let v = std::slice::from_raw_parts(p, GlobalSize(h)).to_vec();
            let _ = GlobalUnlock(h);
            Some(v)
        };
        let png = RegisterClipboardFormatW(w!("PNG"));
        let mut grezza = None;
        let mut cosa = Copiato::Altro;
        if c_e(FILE) {
            if let Ok(h) = GetClipboardData(FILE) {
                let h = HDROP(h.0);
                cosa = Copiato::File((0..DragQueryFileW(h, u32::MAX, None)).map(|i| {
                    let mut nome = vec![0u16; DragQueryFileW(h, i, None) as usize + 1];
                    let quanti = DragQueryFileW(h, i, Some(&mut nome)) as usize;
                    String::from_utf16_lossy(&nome[..quanti])
                }).collect());
            }
        } else if !c_e(TESTO) {
            match dati(png).filter(|b| b.starts_with(b"\x89PNG")) { Some(b) => cosa = Copiato::Png(b), None => grezza = dati(DIB) }
        }
        let _ = CloseClipboard();
        if let Some(b) = grezza {
            // illeggibile: un PNG vuoto fa dire alla finestra che non si legge
            let i = image::codecs::bmp::BmpDecoder::new_without_file_header(std::io::Cursor::new(b)).and_then(image::DynamicImage::from_decoder);
            cosa = i.map_or(Copiato::Png(Vec::new()), Copiato::Immagine);
        }
        cosa
    }
}

/// Il dialogo «Salva con nome». Da un filo suo, come `scegli_file`.
pub fn scegli_dove(nome: &str) -> Option<String> {
    // SAFETY: come in `scegli_file`.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().ok()?;
        let scelto = (|| -> windows::core::Result<String> {
            let d: IFileSaveDialog = CoCreateInstance(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?;
            d.SetFileName(&HSTRING::from(nome))?;
            d.Show(FindWindowW(None, NOME).ok())?;
            let p = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let t = p.to_string()?;
            CoTaskMemFree(Some(p.0 as *const _));
            Ok(t)
        })();
        CoUninitialize();
        scelto.ok()
    }
}

/// Scrive accanto al file che viene da internet, come fanno i browser: Office lo apre in visualizzazione protetta,
/// e Windows avvisa prima di avviare un programma. La copia salvata altrove lo porta con se'.
pub fn da_internet(p: &Path) {
    let mut segno = p.as_os_str().to_owned();
    segno.push(":Zone.Identifier");
    let _ = std::fs::write(segno, "[ZoneTransfer]\r\nZoneId=3\r\n");
}

pub fn mostra_nella_cartella(p: &Path) {
    if p.is_file() { let _ = Command::new("explorer.exe").raw_arg(format!("/select,\"{}\"", p.display())).spawn(); }
}

/// Foto, video, audio e documenti senza macro si aprono col programma di Windows. Tutto il resto si mostra nella sua
/// cartella: un file arrivato in una chat puo' essere un programma, e non deve partire con un clic.
pub fn apri_file(p: &Path) {
    const DA_APRIRE: [&str; 21] = ["jpg", "jpeg", "png", "webp", "gif", "mp4", "mov", "webm", "mp3", "m4a", "ogg", "oga", "pdf", "txt", "csv", "docx", "xlsx", "pptx", "odt", "ods", "zip"];
    if !p.is_file() { return }
    da_internet(p);
    let sicuro = p.extension().is_some_and(|e| DA_APRIRE.iter().any(|x| e.eq_ignore_ascii_case(x)));
    if sicuro { let _ = Command::new("explorer.exe").arg(p).spawn(); } else { mostra_nella_cartella(p) }
}

/// Col browser predefinito. Solo indirizzi web: niente file, programmi o altri schemi. In una prova lo dice e basta.
pub fn apri_sito(url: &str) {
    if !["http://", "https://"].iter().any(|h| url.get(..h.len()).is_some_and(|x| x.eq_ignore_ascii_case(h))) { return }
    if crate::prove::in_prova() { return println!("browser: {url}") }
    // SAFETY: le stringhe vivono per tutta la chiamata.
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(url), None, None, SW_SHOWNORMAL); }
}
