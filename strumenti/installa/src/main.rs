//! L'INSTALLATORE DI THE CHAT: mette i file in `%LOCALAPPDATA%\Programs\THE CHAT`, i collegamenti sul desktop e nel menu
//! Start, e apre l'app. Non chiede permessi di amministratore. Rifatto sopra una versione gia' installata tiene `data\`.
//! PROVE: `--in <cartella>` mette li' i file e il collegamento, senza finestre.
#![windows_subsystem = "windows"]
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_LocalAppData, FOLDERID_Programs, IShellLinkW, SHGetKnownFolderPath, ShellLink, KF_FLAG_DEFAULT};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDOK, MB_ICONERROR, MB_ICONINFORMATION, MB_OKCANCEL, MESSAGEBOX_STYLE};
use windows_core::{Interface, GUID, HSTRING};

/// «THE CHAT» o «THE CHAT with Discord»: due app, ognuna nella sua cartella.
const NOME: &str = env!("THECHAT_NOME");

#[path = "../../../src/lingua.rs"]
#[allow(dead_code)]
mod lingua;

static PACCO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pacco.bin"));

fn scrivi(dove: &Path) -> io::Result<()> {
    let mut r = flate2::read::DeflateDecoder::new(PACCO);
    let mut quattro = [0u8; 4];
    loop {
        match r.read_exact(&mut quattro) { Ok(()) => {} Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(()), Err(e) => return Err(e) }
        let mut nome = vec![0; u32::from_le_bytes(quattro) as usize];
        r.read_exact(&mut nome)?;
        let mut otto = [0u8; 8];
        r.read_exact(&mut otto)?;
        let mut dati = vec![0; u64::from_le_bytes(otto) as usize];
        r.read_exact(&mut dati)?;
        let p = dove.join(String::from_utf8_lossy(&nome).as_ref());
        std::fs::create_dir_all(p.parent().unwrap())?;
        std::fs::write(p, dati)?;
    }
}

fn cartella(quale: &GUID) -> windows_core::Result<PathBuf> {
    unsafe { Ok(PathBuf::from(SHGetKnownFolderPath(quale, KF_FLAG_DEFAULT, None)?.to_string()?)) }
}

fn collega(exe: &Path, dove: PathBuf) -> windows_core::Result<()> {
    unsafe {
        let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        l.SetPath(&HSTRING::from(exe))?;
        l.SetWorkingDirectory(&HSTRING::from(exe.parent().unwrap()))?;
        l.cast::<IPersistFile>()?.Save(&HSTRING::from(dove.join(format!("{NOME}.lnk")).as_path()), true)
    }
}

fn dice(testo: &str, come: MESSAGEBOX_STYLE) -> bool {
    unsafe { MessageBoxW(None, &HSTRING::from(testo), &HSTRING::from(NOME), come) == IDOK }
}

fn installa() -> Result<(), String> {
    unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
    let dove = cartella(&FOLDERID_LocalAppData).map_err(|e| e.message())?.join("Programs").join(NOME);
    // sopra un'app che c'e' gia' si parla la sua lingua: senza una scelta e' di quando c'era solo l'italiano
    if let Ok(i) = std::fs::read_to_string(dove.join("data").join("settings.json")) { lingua::scegli((!i.contains(r#""lingua": "en""#)) as usize); }
    if !dice(&trf!("Installo {} {} in\n{}\n\ncon un collegamento sul desktop e uno nel menu Start.", NOME, env!("CARGO_PKG_VERSION"), dove.display()), MB_OKCANCEL | MB_ICONINFORMATION) { return Ok(()) }
    scrivi(&dove).map_err(|e| trf!("Non riesco a scrivere i file: {}\n\nSe THE CHAT è aperta, chiudila e riprova.", e))?;
    let exe = dove.join(format!("{NOME}.exe"));
    for q in [FOLDERID_Desktop, FOLDERID_Programs] { cartella(&q).and_then(|c| collega(&exe, c)).map_err(|e| trf!("I file ci sono, ma non riesco a creare il collegamento: {}", e.message()))? }
    std::process::Command::new(&exe).current_dir(&dove).spawn().map(drop).map_err(|e| trf!("Installata, ma non si apre: {}", e))
}

fn main() {
    let a: Vec<_> = std::env::args_os().collect();
    if a.get(1).is_some_and(|x| x == "--in") && a.len() == 3 { 
        let dove = PathBuf::from(&a[2]);
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); }
        std::process::exit(if scrivi(&dove).is_ok() && collega(&dove.join(format!("{NOME}.exe")), dove).is_ok() { 0 } else { 1 })
    }
    if let Err(e) = installa() { dice(&e, MB_ICONERROR); std::process::exit(1) }
}
