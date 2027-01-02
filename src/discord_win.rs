//! DISCORD DENTRO LA FINESTRA, SU WINDOWS: cio' che sul Mac fa `discord.m`. Si apre il Discord Phoenix installato con dentro l'incasso
//! (`src/incasso-windows`): la sua finestra diventa di THE CHAT, sta sul riquadro e se ne vede solo quel pezzo. I suoi file non si toccano:
//! incasso e tema vivono in memoria, finche' resta aperto. Non si legge niente di cio' che mostra.
use std::cell::{Cell, RefCell};
use std::ffi::{c_void, OsString};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use windows::core::{s, w, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, POINT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Diagnostics::Debug::WriteProcessMemory;
use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS};
use windows::Win32::System::JobObjects::{AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation, SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK};
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Memory::{VirtualAllocEx, MEM_COMMIT, MEM_RESERVE, PAGE_READWRITE};
use windows::Win32::System::Threading::*;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, ReleaseCapture, VK_LBUTTON, VK_RBUTTON};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::*;

#[path = "incasso-windows/src/patto.rs"]
#[allow(dead_code)]
mod patto;
use patto::{Pezzo, Posto};

/// Come sta: gli stessi numeri di `discord.m`, piu' l'ultimo.
const DENTRO: i32 = 0;
const MANCA: i32 = 1;
const AVVISO: i32 = 2;
const SPENTO: i32 = 3;
const ARRIVA: i32 = 4;
const GUARDALO: i32 = 5;
const VESTITO: i32 = 6;
const NUDO: i32 = 7;
const NON_LETTI: i32 = 8;
/// E' gia' aperto per conto suo: due insieme sugli stessi dati no.
pub const ALTROVE: i32 = 9;

#[derive(Clone, Copy, Default)]
struct Riq { x: f64, y: f64, largo: f64, alto: f64 }

#[derive(Clone, Copy, Default)]
struct Ora {
    casa: isize, sua: isize, pid: u32, processo: isize, lavoro: isize, msg: u32,
    posto: Riq, lato: Riq, raggio: f64,
    /// si guarda Discord; ha una foto aperta; e' a schermo intero; l'ha chiuso l'utente; THE CHAT si chiude
    acceso: bool, foto: bool, pieno: bool, fermo: bool, fine: bool,
    minimo: (f64, f64), detto: i32, mandato: Option<Posto>, giro: u32,
    /// l'evento che dice a Discord di finire; l'incasso e' dentro
    via: isize, caricato: bool,
    /// l'ultima volta non ha risposto; si sta trascinando
    sordo: bool, in_moto: bool,
}
thread_local! {
    static ORA: Cell<Ora> = Cell::new(Ora { detto: -1, ..Default::default() });
    static DICE: Cell<Option<fn(i32, f64, f64)>> = const { Cell::new(None) };
    static RONDA: RefCell<slint::Timer> = RefCell::default();
}
fn ora() -> Ora { ORA.get() }
fn cambia(f: impl FnOnce(&mut Ora)) { let mut o = ORA.get(); f(&mut o); ORA.set(o) }
fn dice(s: i32, a: f64, b: f64) { if let Some(d) = DICE.get() { d(s, a, b) } }
fn h(x: isize) -> HWND { HWND(x as *mut _) }
fn racconta(s: i32) { let o = ora(); if o.detto != s { cambia(|o| o.detto = s); dice(s, o.minimo.0, o.minimo.1) } }

// ---- dove sta Discord

/// In una prova c'e' solo il finto: quello vero non si cerca nemmeno.
fn locali() -> Option<PathBuf> {
    if crate::prove::coi_gesti() { return std::env::var_os("THECHAT_DISCORD_FINTO").map(PathBuf::from) }
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
}
/// L'eseguibile di un Discord Phoenix in questa cartella. Quello vecchio, in Electron, ha gli stessi nomi ma accanto ha `Update.exe`.
fn phoenix(c: &Path) -> Option<PathBuf> {
    let scheda = std::fs::read_to_string(c.join("discord-packaging.json")).ok();
    if c.join("Update.exe").exists() || (scheda.is_none() && !c.join("discord_media.exe").is_file()) { return None }
    let nome = scheda.as_deref().and_then(|t| the_chat::json::parse(t).ok()).and_then(|v| Some(v.as_object()?.get("runtime_executable")?.as_str()?.to_string()));
    let trovato = nome.iter().map(String::as_str).chain(["Discord.exe", "DiscordDevelopment.exe", "DiscordCanary.exe", "DiscordPTB.exe"])
        .filter(|n| Path::new(n).file_name() == Some(n.as_ref())).map(|n| c.join(n)).find(|p| p.is_file());
    trovato
}
fn installato() -> Option<PathBuf> {
    let l = locali()?;
    for base in [l.clone(), l.join("Programs")] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(&base).into_iter().flatten().flatten().filter(|e| e.file_name().to_string_lossy().starts_with("Discord")).map(|e| e.path()).collect();
        // prima quello che si chiama come Phoenix
        v.sort_by_key(|p| (p.file_name() != Some("DiscordPhoenix".as_ref()), p.clone()));
        for c in v {
            let mut dentro: Vec<_> = std::fs::read_dir(&c).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("phoenix-"))).collect();
            dentro.sort_by_key(|p| std::cmp::Reverse(p.file_name().map(|n| n.to_string_lossy().split(['-', '.']).filter_map(|x| x.parse::<u64>().ok()).collect::<Vec<_>>())));
            if let Some(e) = [c.clone(), c.join("app")].iter().chain(&dentro).find_map(|c| phoenix(c)) { return Some(e) }
        }
    }
    None
}
/// Dove stanno il tema e il «va bene» dell'utente.
fn casa_tema() -> Option<PathBuf> { Some(locali()?.join("THE CHAT Discord")) }
fn accanto(n: &str) -> Option<PathBuf> { std::env::current_exe().ok()?.parent().map(|c| c.join("discord").join(n)).filter(|p| p.exists()) }

/// Gia' aperto, e non da noi? Vale anche se parte da un'altra cartella (una versione di prima): i dati sono gli stessi.
fn aperto_da_solo(exe: &Path) -> bool {
    let minuscolo = |p: &Path| p.to_string_lossy().to_lowercase();
    let Some(casa) = locali().map(|l| minuscolo(&l)) else { return false };
    let nome = exe.file_name().unwrap_or_default();
    // SAFETY: ogni manico si chiude; i testi stanno nelle strutture passate.
    unsafe {
        let Ok(f) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut trovato, mut c_e) = (false, Process32FirstW(f, &mut e).is_ok());
        while c_e && !trovato {
            let n = e.szExeFile.iter().position(|x| *x == 0).unwrap_or(0);
            if OsString::from_wide(&e.szExeFile[..n]).eq_ignore_ascii_case(nome) && e.th32ProcessID != ora().pid {
                if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, e.th32ProcessID) {
                    let mut t = vec![0u16; 1024];
                    let mut quanti = t.len() as u32;
                    if QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(t.as_mut_ptr()), &mut quanti).is_ok() { let p = PathBuf::from(OsString::from_wide(&t[..quanti as usize])); trovato = Path::new(&minuscolo(&p)).starts_with(&casa) && p.parent().and_then(phoenix).is_some() }
                    let _ = CloseHandle(p);
                }
            }
            c_e = Process32NextW(f, &mut e).is_ok();
        }
        let _ = CloseHandle(f);
        trovato
    }
}

// ---- aprirlo

/// I file del tema in una cartella nostra: la libreria ci tiene anche i suoi appunti.
fn prepara_tema() -> Option<(PathBuf, PathBuf)> {
    let (dll, casa) = (accanto("phoenix.dll")?, casa_tema()?.join("tema"));
    fn copia(da: &Path, a: &Path) -> std::io::Result<()> {
        if !da.is_dir() { return std::fs::copy(da, a).map(drop) }
        std::fs::create_dir_all(a)?;
        for e in std::fs::read_dir(da)? { let e = e?; copia(&e.path(), &a.join(e.file_name()))? }
        Ok(())
    }
    std::fs::create_dir_all(&casa).ok()?;
    for n in ["themes", "themes.json"] { copia(&accanto(n)?, &casa.join(n)).ok()? }
    Some((dll, casa))
}

/// Apre Discord fermo, gli fa caricare le nostre librerie prima di tutto il resto, e lo lascia partire.
fn apri(exe: &Path) -> windows::core::Result<()> {
    // senza, Discord si aprirebbe per conto suo
    let incasso = accanto("thechat_incasso.dll").ok_or_else(|| windows::core::Error::from_hresult(windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.to_hresult()))?;
    // una prova decide se vestirlo; il finto si dice vestito anche senza il tema costruito
    let chiesto = !crate::prove::coi_gesti() || std::env::var_os("THECHAT_DISCORD_VESTITO").is_some();
    let tema = if chiesto { prepara_tema() } else { None };
    let vestito = tema.is_some() || (chiesto && crate::prove::coi_gesti());
    let mut amb: Vec<u16> = Vec::new();
    let mut voce = |n: &std::ffi::OsStr, v: &std::ffi::OsStr| { amb.extend(n.encode_wide()); amb.push(b'=' as u16); amb.extend(v.encode_wide()); amb.push(0) };
    for (n, v) in std::env::vars_os().filter(|(n, _)| n != patto::CASA && n != "PHOENIX_HOME") { voce(&n, &v) }
    voce(patto::CASA.as_ref(), format!("{} {}", std::process::id(), ora().casa).as_ref());
    if let Some((_, c)) = &tema { voce("PHOENIX_HOME".as_ref(), c.as_os_str()) }
    amb.push(0);
    let librerie: Vec<PathBuf> = std::iter::once(incasso).chain(tema.map(|t| t.0)).collect();
    let mut riga: Vec<u16> = format!("\"{}\"", exe.display()).encode_utf16().chain([0]).collect();
    // SAFETY: i testi finiscono con uno zero e vivono per tutta la chiamata; i manici si chiudono o restano in `ORA`.
    unsafe {
        let avvio = STARTUPINFOW { cb: size_of::<STARTUPINFOW>() as u32, ..Default::default() };
        let mut nato = PROCESS_INFORMATION::default();
        CreateProcessW(&HSTRING::from(exe), Some(PWSTR(riga.as_mut_ptr())), None, None, false, CREATE_SUSPENDED | CREATE_UNICODE_ENVIRONMENT, Some(amb.as_ptr() as *const c_void), &HSTRING::from(exe.parent().unwrap_or(exe)), &avvio, &mut nato)?;
        let fatto = (|| {
            // se THE CHAT finisce di colpo, finisce anche lui
            AssignProcessToJobObject(HANDLE(ora().lavoro as *mut _), nato.hProcess)?;
            let carica = GetProcAddress(GetModuleHandleW(w!("kernel32.dll"))?, s!("LoadLibraryW")).ok_or_else(windows::core::Error::from_thread)?;
            for l in &librerie {
                let t: Vec<u16> = l.as_os_str().encode_wide().chain([0]).collect();
                let la = VirtualAllocEx(nato.hProcess, None, t.len() * 2, MEM_COMMIT | MEM_RESERVE, PAGE_READWRITE);
                if la.is_null() { return Err(windows::core::Error::from_thread()) }
                WriteProcessMemory(nato.hProcess, la, t.as_ptr() as *const c_void, t.len() * 2, None)?;
                if QueueUserAPC(Some(std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(usize)>(carica)), nato.hThread, la as usize) == 0 { return Err(windows::core::Error::from_thread()) }
            }
            if ResumeThread(nato.hThread) == u32::MAX { return Err(windows::core::Error::from_thread()) }
            Ok(())
        })();
        let _ = CloseHandle(nato.hThread);
        if let Err(e) = fatto { let _ = TerminateProcess(nato.hProcess, 1); let _ = CloseHandle(nato.hProcess); return Err(e) }
        let giro = ora().giro + 1;
        cambia(|o| { o.pid = nato.dwProcessId; o.processo = nato.hProcess.0 as isize; o.sua = 0; o.mandato = None; o.foto = false; o.pieno = false; o.giro = giro; o.caricato = false });
        dice(if vestito { VESTITO } else { NUDO }, 0.0, 0.0);
        let p = nato.hProcess.0 as isize;
        std::thread::spawn(move || { WaitForSingleObject(HANDLE(p as *mut _), INFINITE); let _ = slint::invoke_from_event_loop(move || finito(giro)); });
        // l'incasso entra prima che Discord cominci. Se non c'e' riuscito (un antivirus?) Discord si aprirebbe per conto suo: si chiude e lo si dice.
        // Se c'e', si aspetta quanto serve: puo' essere un aggiornamento
        slint::Timer::single_shot(Duration::from_secs(10), move || if ora().giro == giro && !ora().caricato && ora().processo != 0 { let _ = TerminateProcess(HANDLE(ora().processo as *mut _), 1); });
    }
    Ok(())
}
fn finito(giro: u32) {
    let o = ora();
    if o.giro != giro || o.processo == 0 { return }
    unsafe { let _ = CloseHandle(HANDLE(o.processo as *mut _)); }
    cambia(|o| { o.processo = 0; o.pid = 0; o.sua = 0; o.mandato = None; o.foto = false; o.pieno = false; o.fermo = true });
    dice(NON_LETTI, 0.0, 0.0);
    guarda();
}

/// Si guarda Discord: se non c'e', perche'; se si puo', lo si apre.
fn guarda() {
    let o = ora();
    if !o.acceso || o.fine { return }
    if o.processo != 0 { racconta(if o.sua != 0 { DENTRO } else { ARRIVA }); return }
    let Some(exe) = installato() else { return racconta(MANCA) };
    if !casa_tema().is_some_and(|c| c.join("accepted").exists()) { return racconta(AVVISO) }
    if aperto_da_solo(&exe) { return racconta(ALTROVE) }
    // chiuso quello di prima, si apre da se'
    if o.detto == ALTROVE { cambia(|o| o.fermo = false) }
    if ora().fermo { return racconta(SPENTO) }
    racconta(ARRIVA);
    if apri(&exe).is_err() { cambia(|o| o.fermo = true); racconta(SPENTO) }
}

// ---- tenerlo al suo posto

fn posto(o: &Ora) -> Posto {
    let mut c = POINT::default();
    // SAFETY: la finestra e' di questo filo.
    let (k, si_vede) = unsafe { let _ = ClientToScreen(h(o.casa), &mut c); (GetDpiForWindow(h(o.casa)).max(96) as f64 / 96.0, o.acceso && !o.fine && IsWindowVisible(h(o.casa)).as_bool() && !IsIconic(h(o.casa)).as_bool()) };
    let px = |v: f64| (v * k).round() as i32;
    let (p, l) = (o.posto, o.lato);
    let col_lato = l.largo > 50.0 && l.alto > 50.0;
    let (x0, y0) = (px(if col_lato { l.x } else { p.x }), px(p.y));
    let (largo, alto) = (px(p.x + p.largo) - x0, px(p.y + p.alto) - y0);
    let intera = Pezzo { x: 0, y: 0, largo, alto };
    let pezzi = if o.foto || !col_lato { [intera, Pezzo::default()] } else {
        // fino al riquadro: in mezzo non resta una striscia che taglierebbe i menu di Discord. I due fili li fa il tema
        [Pezzo { x: px(p.x) - x0, y: 0, largo: px(p.x + p.largo) - px(p.x), alto }, Pezzo { x: 0, y: px(l.y) - y0, largo: px(p.x) - x0 + px(o.raggio), alto: px(l.y + l.alto) - px(l.y) }]
    };
    Posto { x: c.x + x0, y: c.y + y0, largo, alto, si_vede: si_vede as i32, raggio: px(o.raggio), pezzi }
}

/// Dice a Discord dove stare, e aspetta che ci sia: cosi' le due finestre si muovono insieme. Bloccato, non lo si aspetta.
fn metti() {
    let o = ora();
    if o.sua == 0 || o.casa == 0 || o.posto.largo <= 50.0 || o.posto.alto <= 50.0 { return }
    let p = posto(&o);
    // ridotta a icona la finestra sta a -32000: la' non deve andarci
    let p = if p.si_vede == 0 { match o.mandato { Some(m) => Posto { si_vede: 0, ..m }, None => p } } else { p };
    if o.mandato == Some(p) { return }
    cambia(|o| o.mandato = Some(p));
    let c = COPYDATASTRUCT { dwData: patto::POSTO, cbData: size_of::<Posto>() as u32, lpData: &p as *const _ as *mut c_void };
    let mut r = 0usize;
    // SAFETY: `p` e `c` vivono per tutta la chiamata; il sistema ne copia il contenuto.
    let sentito = unsafe { SendMessageTimeoutW(h(o.sua), WM_COPYDATA, WPARAM(o.casa as usize), LPARAM(&c as *const _ as isize), SMTO_ABORTIFHUNG, if o.sordo { 5 } else { 120 }, Some(&mut r)) }.0 != 0 && r == 1;
    cambia(|o| o.sordo = !sentito);
    if !sentito && ora().mandato == Some(p) {
        cambia(|o| o.mandato = None);
        slint::Timer::single_shot(Duration::from_millis(250), || { metti(); if !ora().sordo { tastiera() } });
    }
}

fn sente(cosa: usize, v: isize) {
    let o = ora();
    match cosa {
        patto::DENTRO => cambia(|o| o.caricato = true),
        patto::ECCOMI => {
            let mut pid = 0;
            unsafe { GetWindowThreadProcessId(h(v), Some(&mut pid)); }
            if pid == 0 || pid != o.pid || o.fine { return }
            cambia(|o| { o.sua = v; o.mandato = None; o.pieno = false });
            metti();
            if o.acceso { racconta(DENTRO); tastiera() }
        }
        _ if o.sua == 0 || o.fine => {}
        // come se si premesse la barra di THE CHAT: la sposta Windows. Se il tasto e' gia' su, la finestra resterebbe attaccata al puntatore
        patto::PRESA => unsafe { if GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON }.0 as i32) >= 0 { return } insieme(true); let _ = ReleaseCapture(); let _ = SetForegroundWindow(h(o.casa)); let _ = PostMessageW(Some(h(o.casa)), WM_SYSCOMMAND, WPARAM(SC_MOVE as usize | HTCAPTION as usize), LPARAM(0)); },
        patto::RIEMPI => unsafe { let _ = ShowWindow(h(o.casa), if IsZoomed(h(o.casa)).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }); },
        patto::RIDUCI => unsafe { let _ = ShowWindow(h(o.casa), SW_MINIMIZE); },
        patto::CHIUDI => unsafe { let _ = PostMessageW(Some(h(o.casa)), WM_CLOSE, WPARAM(0), LPARAM(0)); },
        patto::VISORE => { cambia(|o| o.foto = v != 0); metti() }
        patto::PIENO => { cambia(|o| { o.pieno = v != 0; o.mandato = None }); metti() }
        patto::MINIMO => {
            let k = unsafe { GetDpiForWindow(h(o.casa)) }.max(96) as f64 / 96.0;
            let m = ((v & 0xffff) as f64 / k, (v >> 16 & 0xffff) as f64 / k);
            if m != o.minimo { cambia(|o| { o.minimo = m; o.detto = -1 }); if o.acceso { racconta(DENTRO) } }
        }
        patto::BOLLINO => dice(NON_LETTI, v as f64, 0.0),
        patto::GUARDALO => { unsafe { if IsIconic(h(o.casa)).as_bool() { let _ = ShowWindow(h(o.casa), SW_RESTORE); } let _ = SetForegroundWindow(h(o.casa)); } dice(GUARDALO, 0.0, 0.0) }
        _ => {}
    }
}

/// Per trascinare, Windows deve sapere anche qui che il tasto e' premuto su Discord: mouse e tastiera dei due si uniscono, e dopo si separano.
fn insieme(si: bool) {
    // SAFETY: solo numeri di filo.
    unsafe {
        let suo = GetWindowThreadProcessId(h(ora().sua), None);
        if suo != 0 { let _ = AttachThreadInput(GetCurrentThreadId(), suo, si); }
    }
    if si { slint::Timer::single_shot(Duration::from_millis(500), || if !ora().in_moto { insieme(false) }) }
}

/// Chi guarda Discord ci scrive subito, senza un clic prima. Non se e' bloccato: dargli la tastiera vorrebbe dire aspettarlo.
fn tastiera() { let o = ora(); unsafe { if o.sua != 0 && o.acceso && !o.sordo && GetForegroundWindow() == h(o.casa) { let _ = SetForegroundWindow(h(o.sua)); } } }

unsafe extern "system" fn procedura(f: HWND, m: u32, w: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if m == ora().msg { sente(w.0, l.0); return LRESULT(0) }
    if m == WM_ENTERSIZEMOVE { cambia(|o| o.in_moto = true) }
    let r = DefSubclassProc(f, m, w, l);
    if m == WM_EXITSIZEMOVE { cambia(|o| o.in_moto = false); insieme(false); tastiera() }
    if m == WM_WINDOWPOSCHANGED || m == WM_DPICHANGED { metti() }
    r
}

// ---- cio' che chiama `discord.rs`

pub fn parti(d: fn(i32, f64, f64), casa: HWND) {
    DICE.set(Some(d));
    // SAFETY: la finestra e' di questo filo, e vive quanto il programma.
    unsafe {
        // vale solo per Discord: il browser aperto da un suo collegamento resta aperto
        let lavoro = CreateJobObjectW(None, PCWSTR::null()).unwrap_or_default();
        let mut i = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        i.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK;
        let _ = SetInformationJobObject(lavoro, JobObjectExtendedLimitInformation, &i as *const _ as *const c_void, size_of_val(&i) as u32);
        let via = CreateEventW(None, true, false, &HSTRING::from(format!("{} {}", patto::VIA, std::process::id()))).unwrap_or_default();
        let msg = RegisterWindowMessageW(&HSTRING::from(patto::MESSAGGIO));
        cambia(|o| { o.casa = casa.0 as isize; o.lavoro = lavoro.0 as isize; o.msg = msg; o.via = via.0 as isize });
        let _ = SetWindowSubclass(casa, Some(procedura), 0x5443, 0);
    }
}
pub fn dove(si: bool, x: f64, y: f64, largo: f64, alto: f64, raggio: f64) {
    let era = ora().acceso;
    let si = si && largo > 50.0 && alto > 50.0;
    cambia(|o| { o.acceso = si; o.posto = Riq { x, y, largo, alto }; o.raggio = raggio; if si && !era { o.detto = -1 } });
    if ora().casa == 0 { return }
    metti();
    if si && !era {
        guarda();
        tastiera();
        // finche' lo si guarda e non c'e' ancora: si e' installato, si e' chiuso l'altro?
        RONDA.with_borrow(|r| r.start(slint::TimerMode::Repeated, Duration::from_secs(1), || if ora().processo == 0 { guarda() }));
    }
    if !si && era { RONDA.with_borrow(|r| r.stop()) }
}
pub fn lato(si: bool, x: f64, y: f64, largo: f64, alto: f64) { cambia(|o| o.lato = if si { Riq { x, y, largo, alto } } else { Riq::default() }) }
/// 0 apri; 1 l'utente ha letto l'avviso e va avanti.
pub fn fai(cosa: i32) {
    if cosa == 1 { if let Some(c) = casa_tema() { let _ = std::fs::create_dir_all(&c); let _ = std::fs::write(c.join("accepted"), ""); } }
    cambia(|o| o.fermo = false);
    guarda();
}

/// THE CHAT si chiude: Discord sparisce subito, e finisce per conto suo.
pub fn lascia() {
    cambia(|o| o.fine = true);
    metti();
    unsafe { let _ = SetEvent(HANDLE(ora().via as *mut _)); }
}
/// Aspetta che Discord abbia salvato le sue cose. Dopo, chi resta finisce col programma. Nell'attesa si risponde alle finestre: la sua e' legata alla nostra.
pub fn aspetta() {
    let o = ora();
    if o.processo == 0 { return }
    crate::sistema::cedi(h(o.casa));
    let da = std::time::Instant::now();
    while da.elapsed() < Duration::from_secs(10) {
        // SAFETY: il manico e' ancora nostro.
        unsafe {
            if MsgWaitForMultipleObjects(Some(&[HANDLE(o.processo as *mut _)]), false, 200, QS_SENDMESSAGE) == WAIT_OBJECT_0 { return }
            let mut m = MSG::default();
            let _ = PeekMessageW(&mut m, None, 0, 0, PM_NOREMOVE | PM_QS_SENDMESSAGE);
        }
    }
}

/// Per le prove.
pub fn come() -> String {
    let o = ora();
    format!("stato={} sua={} pid={} acceso={} foto={} pieno={} fermo={} minimo={}x{} posto={:?}", o.detto, o.sua, o.pid, o.acceso as u8, o.foto as u8, o.pieno as u8, o.fermo as u8, o.minimo.0, o.minimo.1, o.mandato.map(|m| (m.x, m.y, m.largo, m.alto, m.si_vede)))
}
