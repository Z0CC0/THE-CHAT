//! L'INCASSO PER WINDOWS: la meta' che gira dentro il Discord aperto da THE CHAT (`thechat_incasso.dll`). L'altra e' `src/discord_win.rs`; sul
//! Mac e' `src/incasso.m`. Tocca solo la finestra: la fa stare dove dice THE CHAT, senza cornice, senza posto nella barra delle applicazioni
//! ne' icona accanto all'orologio. Non legge messaggi ne' tasti scritti, non parla con la rete e non cambia cio' che Discord fa.
//!
//! Tutto gira sul filo dell'interfaccia di Discord, tranne la guardia che aspetta la fine di THE CHAT.
use std::cell::{Cell, RefCell};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, AtomicUsize, Ordering::Relaxed};

use windows::core::{BOOL, HRESULT, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HANDLE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, GetMonitorInfoW, MonitorFromWindow, SetWindowRgn, HRGN, MONITORINFO, MONITOR_DEFAULTTONEAREST, RGN_OR};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Memory::{VirtualProtect, PAGE_PROTECTION_FLAGS, PAGE_READWRITE};
use windows::Win32::System::SystemServices::{DLL_PROCESS_ATTACH, IMAGE_DOS_HEADER, IMAGE_IMPORT_DESCRIPTOR};
use windows::Win32::System::Threading::{AttachThreadInput, GetCurrentProcess, GetCurrentThreadId, OpenEventW, OpenProcess, Sleep, TerminateProcess, WaitForMultipleObjects, INFINITE, PROCESS_SYNCHRONIZE, SYNCHRONIZATION_SYNCHRONIZE};
use windows::Win32::UI::Shell::{ITaskbarList3, TaskbarList, NIF_STATE, NIS_HIDDEN, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::*;

#[path = "patto.rs"]
mod patto;
use patto::*;

static CASA_F: AtomicIsize = AtomicIsize::new(0);
static CASA_P: AtomicU32 = AtomicU32::new(0);
static FILO: AtomicU32 = AtomicU32::new(0);
static MSG: AtomicU32 = AtomicU32::new(0);
/// La finestra principale di Discord.
static SUA: AtomicIsize = AtomicIsize::new(0);
static FOTO: AtomicBool = AtomicBool::new(false);
static VISTE: AtomicU32 = AtomicU32::new(0);
static BADGE: AtomicI32 = AtomicI32::new(0);
static TOGLI_ICONA: AtomicUsize = AtomicUsize::new(0);
static SEGNA: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Le finestre di Discord prese in cura, e la procedura che avevano.
    static PRIMA: RefCell<Vec<(isize, isize)>> = const { RefCell::new(Vec::new()) };
    /// Ci stiamo muovendo noi, per conto di THE CHAT.
    static NOI: Cell<bool> = const { Cell::new(false) };
    static POSTO_ORA: Cell<Option<Posto>> = const { Cell::new(None) };
    /// Discord si e' preso lo schermo intero: un video, una diretta.
    static PIENO_ORA: Cell<bool> = const { Cell::new(false) };
    static MINIMO_ORA: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    static VISTE_PRIMA: Cell<u32> = const { Cell::new(0) };
}

fn sua() -> HWND { HWND(SUA.load(Relaxed) as *mut _) }
fn di(cosa: usize, v: isize) {
    let c = CASA_F.load(Relaxed);
    if c != 0 { unsafe { let _ = PostMessageW(Some(HWND(c as *mut _)), MSG.load(Relaxed), WPARAM(cosa), LPARAM(v)); } }
}

// ---- la fine

/// Il giro degli eventi di Discord finisce come quando lo si chiude da solo. Se non basta, dopo un po' finisce il processo: senza THE CHAT
/// resterebbe acceso e invisibile.
fn basta() {
    static GIA: AtomicBool = AtomicBool::new(false);
    if GIA.swap(true, Relaxed) { return }
    std::thread::spawn(|| unsafe {
        // appena aperto puo' non avere ancora il suo giro degli eventi: glielo si ridice
        for _ in 0..32 { let _ = PostThreadMessageW(FILO.load(Relaxed), WM_QUIT, WPARAM(0), LPARAM(0)); Sleep(250); }
        let _ = TerminateProcess(GetCurrentProcess(), 0);
    });
}
fn guardia() {
    unsafe {
        let p = CASA_P.load(Relaxed);
        let quali: Vec<HANDLE> = OpenProcess(PROCESS_SYNCHRONIZE, false, p).into_iter().chain(OpenEventW(SYNCHRONIZATION_SYNCHRONIZE, false, &HSTRING::from(format!("{VIA} {p}")))).collect();
        if !quali.is_empty() { WaitForMultipleObjects(&quali, false, INFINITE); }
    }
    basta();
}

// ---- le finestre

fn classe(f: HWND) -> String { let mut t = [0u16; 64]; let n = unsafe { GetClassNameW(f, &mut t) }; String::from_utf16_lossy(&t[..n.max(0) as usize]) }

/// Gli eventi delle finestre di questo filo, prima che succedano.
unsafe extern "system" fn ganci(codice: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    let f = HWND(w.0 as *mut _);
    if codice == HCBT_CREATEWND as i32 && classe(f) == "Zed::Window" {
        let c = &*(*(l.0 as *const CBT_CREATEWNDW)).lpcs;
        let st = WINDOW_STYLE(c.style as u32);
        // quella principale si allarga e non ha nessuno sopra; menu e avvisi restano come sono
        if c.hwndParent.is_invalid() && st.contains(WS_THICKFRAME) && !st.contains(WS_POPUP) { cura(f) }
    }
    // «riduci» e «allarga» chiesti direttamente a Windows
    if codice == HCBT_MINMAX as i32 && f == sua() {
        let come = SHOW_WINDOW_CMD((l.0 & 0xffff) as i32);
        if POSTO_ORA.get().is_none() { presentati(f); return LRESULT(1) }
        if [SW_MINIMIZE, SW_SHOWMINIMIZED, SW_SHOWMINNOACTIVE].contains(&come) { di(RIDUCI, 0) } else { di(RIEMPI, 0) }
        return LRESULT(1);
    }
    CallNextHookEx(None, codice, w, l)
}

fn cura(f: HWND) {
    unsafe {
        let era = SetWindowLongPtrW(f, GWLP_WNDPROC, procedura as *const () as isize);
        if era == 0 { return }
        PRIMA.with_borrow_mut(|v| v.push((f.0 as isize, era)));
    }
    if SUA.load(Relaxed) == 0 { SUA.store(f.0 as isize, Relaxed) }
}

/// Alla prima volta che Discord vuole mostrarsi: diventa di THE CHAT, e aspetta di sapere dove mettersi.
fn presentati(f: HWND) {
    unsafe {
        let st = GetWindowLongPtrW(f, GWL_EXSTYLE);
        let vuole = (st & !(WS_EX_APPWINDOW.0 as isize)) | WS_EX_TOOLWINDOW.0 as isize;
        if st != vuole { SetWindowLongPtrW(f, GWL_EXSTYLE, vuole); }
        let casa = HWND(CASA_F.load(Relaxed) as *mut _);
        SetWindowLongPtrW(f, GWLP_HWNDPARENT, casa.0 as isize);
        // cosi' Windows mette in comune mouse e tastiera dei due programmi: se uno si blocca, aspetterebbe anche l'altro
        let _ = AttachThreadInput(GetCurrentThreadId(), GetWindowThreadProcessId(casa, None), false);
        let _ = DwmSetWindowAttribute(f, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_DONOTROUND as *const _ as *const _, 4);
        bollino();
    }
    di(ECCOMI, f.0 as isize);
}

fn regione(p: &Posto) -> HRGN {
    unsafe {
        let [r, l] = p.pezzi;
        let tutta = CreateRoundRectRgn(r.x, r.y, r.x + r.largo + 1, r.y + r.alto + 1, p.raggio * 2, p.raggio * 2);
        if l.largo > 0 && l.alto > 0 {
            let altra = CreateRectRgn(l.x, l.y, l.x + l.largo, l.y + l.alto);
            CombineRgn(Some(tutta), Some(tutta), Some(altra), RGN_OR);
            let _ = DeleteObject(altra.into());
        }
        tutta
    }
}

fn metti(f: HWND, p: Posto) {
    DA_RIMETTERE.set(None);
    if PIENO_ORA.get() {
        // a schermo intero resta dov'e', ma se si guarda altro o si chiude sparisce
        POSTO_ORA.set(Some(p));
        if (p.si_vede != 0) != unsafe { IsWindowVisible(f).as_bool() } {
            NOI.set(true);
            unsafe { let _ = SetWindowPos(f, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | if p.si_vede != 0 { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW }); }
            NOI.set(false);
        }
        return
    }
    let era = POSTO_ORA.replace(Some(p));
    if era == Some(p) { return }
    unsafe {
        NOI.set(true);
        let stessa = era.is_some_and(|e| (e.largo, e.alto, e.raggio, e.pezzi) == (p.largo, p.alto, p.raggio, p.pezzi));
        let mut come = SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOOWNERZORDER | if p.si_vede != 0 { SWP_SHOWWINDOW } else { SWP_HIDEWINDOW };
        if era.is_none() { come |= SWP_FRAMECHANGED }
        if !stessa { SetWindowRgn(f, Some(regione(&p)), false); }
        // nascosta, la tastiera non deve restarle
        if p.si_vede == 0 && GetForegroundWindow() == f { let _ = SetForegroundWindow(HWND(CASA_F.load(Relaxed) as *mut _)); }
        let _ = SetWindowPos(f, None, p.x, p.y, p.largo, p.alto, come);
        NOI.set(false);
    }
    if !era.is_some_and(|e| (e.largo, e.alto) == (p.largo, p.alto)) { quanto_serve(f) }
}

/// Quanto gli serve almeno. Windows lo chiederebbe da se' nel passaggio che qui si salta (WM_WINDOWPOSCHANGING).
fn quanto_serve(f: HWND) { let mut i = MINMAXINFO::default(); unsafe { SendMessageW(f, WM_GETMINMAXINFO, None, Some(LPARAM(&mut i as *mut _ as isize))); } }

fn schermo(f: HWND) -> RECT {
    let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    unsafe { let _ = GetMonitorInfoW(MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST), &mut m); }
    m.rcMonitor
}

fn pieno(f: HWND, si: bool) {
    if PIENO_ORA.replace(si) == si { return }
    unsafe { if si { SetWindowRgn(f, None, true); } }
    di(PIENO, si as isize);
    if !si { if let Some(p) = POSTO_ORA.take() { unsafe { SetTimer(Some(f), OROLOGIO_TORNA, 1, None); } POSTO_ORA.set(Some(Posto { largo: 0, ..p })); DA_RIMETTERE.set(Some(p)) } }
}
thread_local! { static DA_RIMETTERE: Cell<Option<Posto>> = const { Cell::new(None) }; }

const OROLOGIO_TORNA: usize = 0x5443_0001;
const OROLOGIO_FOTO: usize = 0x5443_0002;
const OROLOGIO_FOTO_TARDI: usize = 0x5443_0003;
const OROLOGIO_GUARDA: usize = 0x5443_0004;

unsafe extern "system" fn procedura(f: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let era = PRIMA.with_borrow(|v| v.iter().find(|x| x.0 == f.0 as isize).map_or(0, |x| x.1));
    if era == 0 { return DefWindowProcW(f, m, w, l) }
    let suo = |m, w, l| CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(era), f, m, w, l);
    if m == WM_NCDESTROY {
        let r = suo(m, w, l);
        PRIMA.with_borrow_mut(|v| v.retain(|x| x.0 != f.0 as isize));
        if f == sua() {
            POSTO_ORA.set(None);
            PIENO_ORA.set(false);
            SUA.store(PRIMA.with_borrow(|v| v.first().map_or(0, |x| x.0)), Relaxed);
            // era una finestra di passaggio, e quella vera c'e' gia'
            if SUA.load(Relaxed) != 0 && IsWindowVisible(sua()).as_bool() { presentati(sua()) }
        }
        return r;
    }
    if f != sua() {
        // un'altra finestra grande al posto di quella di prima: conta l'ultima che si mostra
        if m == WM_WINDOWPOSCHANGING && POSTO_ORA.get().is_none() && (*(l.0 as *const WINDOWPOS)).flags.contains(SWP_SHOWWINDOW) { SUA.store(f.0 as isize, Relaxed) } else { return suo(m, w, l) }
    }
    match m {
        WM_COPYDATA => {
            let c = &*(l.0 as *const COPYDATASTRUCT);
            if c.dwData == POSTO && c.cbData as usize == size_of::<Posto>() { metti(f, std::ptr::read_unaligned(c.lpData as *const Posto)); return LRESULT(1) }
        }
        WM_WINDOWPOSCHANGING => {
            let p = &mut *(l.0 as *mut WINDOWPOS);
            if !NOI.get() {
                if p.flags.contains(SWP_SHOWWINDOW) {
                    p.flags &= !SWP_SHOWWINDOW;
                    if POSTO_ORA.get().is_none() { presentati(f) } else if !IsWindowVisible(f).as_bool() { di(GUARDALO, 0) }
                }
                if p.flags.contains(SWP_HIDEWINDOW) && POSTO_ORA.get().is_some() { p.flags &= !SWP_HIDEWINDOW }
                if POSTO_ORA.get().is_some() && !p.flags.contains(SWP_NOSIZE) {
                    let s = schermo(f);
                    let tutto = (p.x, p.y, p.cx, p.cy) == (s.left, s.top, s.right - s.left, s.bottom - s.top);
                    if tutto { pieno(f, true); return LRESULT(0) }
                    if PIENO_ORA.get() { pieno(f, false) }
                    quanto_serve(f);
                }
                if POSTO_ORA.get().is_some() { p.flags |= SWP_NOMOVE | SWP_NOSIZE }
            }
            // cambiando schermo Discord prova a rimettersi la misura di prima, mentre lo si sposta
            else if let Some(o) = POSTO_ORA.get() { if !p.flags.contains(SWP_NOSIZE) && (p.x, p.y, p.cx, p.cy) != (o.x, o.y, o.largo, o.alto) { p.flags |= SWP_NOMOVE | SWP_NOSIZE } }
            // senza passare da Discord, che rimetterebbe le sue misure minime
            return LRESULT(0);
        }
        // la cornice invisibile di Windows: la sua finestra e' tutta contenuto
        WM_NCCALCSIZE if w.0 != 0 => return LRESULT(0),
        WM_GETMINMAXINFO => {
            let r = suo(m, w, l);
            let i = &mut *(l.0 as *mut MINMAXINFO);
            let serve = (i.ptMinTrackSize.x, i.ptMinTrackSize.y);
            if MINIMO_ORA.replace(serve) != serve { di(MINIMO, (serve.0.clamp(0, 0xffff) as isize) | (serve.1.clamp(0, 0xffff) as isize) << 16) }
            i.ptMinTrackSize = POINT { x: 1, y: 1 };
            i.ptMaxTrackSize = POINT { x: 32000, y: 32000 };
            return r;
        }
        // i bordi da cui si allarga sono quelli di THE CHAT
        WM_NCHITTEST => { let r = suo(m, w, l); return if (HTLEFT..=HTBOTTOMRIGHT).contains(&(r.0 as u32)) { LRESULT(HTCLIENT as isize) } else { r } }
        WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK | WM_NCLBUTTONUP => match (w.0 as u32, m) {
            (HTCAPTION, WM_NCLBUTTONDOWN) => { di(PRESA, 0); return LRESULT(0) }
            (HTCAPTION, WM_NCLBUTTONDBLCLK) | (HTMAXBUTTON, WM_NCLBUTTONUP) => { di(RIEMPI, 0); return LRESULT(0) }
            (HTMINBUTTON, WM_NCLBUTTONUP) => { di(RIDUCI, 0); return LRESULT(0) }
            (HTCLOSE, WM_NCLBUTTONUP) => { di(CHIUDI, 0); return LRESULT(0) }
            (HTMINBUTTON | HTMAXBUTTON | HTCLOSE, _) => return LRESULT(0),
            _ => {}
        },
        WM_NCRBUTTONUP if w.0 as u32 == HTCAPTION => return LRESULT(0),
        WM_SYSCOMMAND => {
            let cosa = match (w.0 & 0xfff0) as u32 { SC_MOVE => PRESA, SC_MAXIMIZE | SC_RESTORE => RIEMPI, SC_MINIMIZE => RIDUCI, SC_CLOSE => CHIUDI, SC_SIZE => 0, _ => return suo(m, w, l) };
            if cosa != 0 { di(cosa, 0) }
            return LRESULT(0);
        }
        WM_CLOSE => { di(CHIUDI, 0); return LRESULT(0) }
        WM_TIMER if w.0 == OROLOGIO_TORNA => { let _ = KillTimer(Some(f), w.0); if let Some(p) = DA_RIMETTERE.take() { metti(f, p) } return LRESULT(0) }
        WM_TIMER if w.0 == OROLOGIO_FOTO || w.0 == OROLOGIO_FOTO_TARDI => {
            let _ = KillTimer(Some(f), w.0);
            if FOTO.load(Relaxed) { VISTE_PRIMA.set(VISTE.load(Relaxed)); ridisponi(f); SetTimer(Some(f), OROLOGIO_GUARDA, 150, None); }
            return LRESULT(0);
        }
        WM_TIMER if w.0 == OROLOGIO_GUARDA => { let _ = KillTimer(Some(f), w.0); if VISTE.load(Relaxed) == VISTE_PRIMA.get() { foto(f, false) } return LRESULT(0) }
        WM_LBUTTONUP | WM_KEYDOWN | WM_MBUTTONUP if FOTO.load(Relaxed) => { SetTimer(Some(f), OROLOGIO_FOTO, 150, None); SetTimer(Some(f), OROLOGIO_FOTO_TARDI, 700, None); }
        M_FOTO => { foto(f, true); return LRESULT(0) }
        _ => {}
    }
    suo(m, w, l)
}

// ---- le foto: come sul Mac (`src/incasso.m`)

/// Un messaggio fra noi e noi.
const M_FOTO: u32 = WM_APP + 0x1443;

/// Per GPUI e' il segno di rifare la finestra da capo. Solo se e' gia' davanti: non cambia chi lo e'.
fn ridisponi(f: HWND) { unsafe { if GetForegroundWindow() == f { SendMessageW(f, WM_ACTIVATE, Some(WPARAM(WA_ACTIVE as usize)), None); } } }
fn foto(f: HWND, si: bool) { if FOTO.swap(si, Relaxed) != si { ridisponi(f); di(VISORE, si as isize) } }

/// Li chiama la libreria del tema: una foto e' a schermo; e lo e' ancora?
#[no_mangle]
pub extern "C" fn thechat_visore() {
    VISTE.fetch_add(1, Relaxed);
    if !FOTO.load(Relaxed) && SUA.load(Relaxed) != 0 { unsafe { let _ = PostMessageW(Some(sua()), M_FOTO, WPARAM(0), LPARAM(0)); } }
}
#[no_mangle]
pub extern "C" fn thechat_foto() -> bool { FOTO.load(Relaxed) }

// ---- i non letti e l'icona accanto all'orologio

/// Scrive `noi` in una tabella di funzioni di questo processo, e da' cio' che c'era.
unsafe fn al_posto(dove: *mut usize, noi: usize) -> usize {
    let mut era = PAGE_PROTECTION_FLAGS(0);
    if VirtualProtect(dove as *const c_void, size_of::<usize>(), PAGE_READWRITE, &mut era).is_err() { return 0 }
    let prima = dove.replace(noi);
    let _ = VirtualProtect(dove as *const c_void, size_of::<usize>(), era, &mut era);
    prima
}

/// Il bollino che Discord mette sulla sua icona nella barra delle applicazioni: qui va sul tasto di THE CHAT.
fn bollino() {
    if SEGNA.load(Relaxed) != 0 { return }
    unsafe {
        let Ok(t) = CoCreateInstance::<_, ITaskbarList3>(&TaskbarList, None, CLSCTX_INPROC_SERVER) else { return };
        // SetOverlayIcon e' la diciannovesima
        let tabella = *(windows::core::Interface::as_raw(&t) as *const *mut usize);
        SEGNA.store(al_posto(tabella.add(18), segna as *const () as usize), Relaxed);
    }
}
unsafe extern "system" fn segna(io: *mut c_void, f: HWND, icona: *mut c_void, detto: PCWSTR) -> HRESULT {
    let t = if detto.is_null() { String::new() } else { detto.to_string().unwrap_or_default() };
    let n = if icona.is_null() { 0 } else { t.chars().skip_while(|c| !c.is_ascii_digit()).take_while(char::is_ascii_digit).collect::<String>().parse().unwrap_or(1).max(1) };
    if BADGE.swap(n, Relaxed) != n { di(BOLLINO, n as isize) }
    std::mem::transmute::<usize, unsafe extern "system" fn(*mut c_void, HWND, *mut c_void, PCWSTR) -> HRESULT>(SEGNA.load(Relaxed))(io, f, icona, detto)
}

/// L'icona accanto all'orologio c'e', ma non si vede: quella che conta e' THE CHAT.
unsafe extern "system" fn icona(cosa: u32, d: *const NOTIFYICONDATAW) -> BOOL {
    let vera = std::mem::transmute::<usize, unsafe extern "system" fn(u32, *const NOTIFYICONDATAW) -> BOOL>(TOGLI_ICONA.load(Relaxed));
    if d.is_null() || (*d).cbSize as usize != size_of::<NOTIFYICONDATAW>() || cosa > 1 { return vera(cosa, d) }
    let mut n = std::ptr::read_unaligned(d);
    n.uFlags |= NIF_STATE;
    n.dwState |= NIS_HIDDEN;
    n.dwStateMask |= NIS_HIDDEN;
    vera(cosa, &n)
}
/// Cambia la voce `Shell_NotifyIconW` fra le funzioni che l'eseguibile chiede a Windows.
unsafe fn senza_icona() {
    let Ok(m) = GetModuleHandleW(None) else { return };
    let base = m.0 as *const u8;
    let pe = base.add((*(base as *const IMAGE_DOS_HEADER)).e_lfanew as usize) as *const windows::Win32::System::Diagnostics::Debug::IMAGE_NT_HEADERS64;
    let d = (*pe).OptionalHeader.DataDirectory[1];
    if d.Size == 0 { return }
    let mut i = base.add(d.VirtualAddress as usize) as *const IMAGE_IMPORT_DESCRIPTOR;
    while (*i).Name != 0 {
        let (mut nome, mut posto) = (base.add((*i).Anonymous.OriginalFirstThunk as usize) as *const usize, base.add((*i).FirstThunk as usize) as *mut usize);
        while (*i).Anonymous.OriginalFirstThunk != 0 && *nome != 0 {
            if *nome >> 63 == 0 && std::ffi::CStr::from_ptr(base.add(*nome + 2) as *const i8) == c"Shell_NotifyIconW" { TOGLI_ICONA.store(*posto, Relaxed); al_posto(posto, icona as *const () as usize); return }
            (nome, posto) = (nome.add(1), posto.add(1));
        }
        i = i.add(1);
    }
}

// ---- l'ingresso

/// Chiamata sul filo principale di Discord, prima che parta.
#[no_mangle]
extern "system" fn DllMain(_: *mut c_void, perche: u32, _: *mut c_void) -> BOOL {
    if perche != DLL_PROCESS_ATTACH { return true.into() }
    let Ok(casa) = std::env::var(CASA) else { return true.into() };
    // i programmi che Discord apre ereditano l'ambiente: l'incasso e' solo per lui
    std::env::remove_var(CASA);
    let mut v = casa.split(' ').filter_map(|x| x.parse::<i64>().ok());
    let (Some(p), Some(f)) = (v.next(), v.next()) else { return true.into() };
    CASA_P.store(p as u32, Relaxed);
    CASA_F.store(f as isize, Relaxed);
    unsafe {
        FILO.store(GetCurrentThreadId(), Relaxed);
        MSG.store(RegisterWindowMessageW(&HSTRING::from(MESSAGGIO)), Relaxed);
        let _ = SetWindowsHookExW(WH_CBT, Some(ganci), None, GetCurrentThreadId());
        senza_icona();
    }
    di(DENTRO, 0);
    std::thread::spawn(guardia);
    true.into()
}
