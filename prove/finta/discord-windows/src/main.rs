//! UN DISCORD FINTO PER WINDOWS: una finestra di classe `Zed::Window` disegnata come fa GPUI (DirectComposition, senza la superficie normale della
//! finestra), con una striscia che si muove a ogni fotogramma. I comandi arrivano da una porta di
//! questo computer (`THECHAT_FINTO_PORTA`), uno per riga; ogni risposta e' una riga.
//!   come  minimo:900x500  foto  via-foto  pieno  torna  blocca:3000  chiamato  bollino:3  riduci  chiudi-lui  esci
use std::cell::Cell;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use windows::core::{w, Interface, Result, HSTRING};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Direct3D::{D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP};
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::DirectComposition::{DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget, IDCompositionVisual};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, ValidateRect, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::{GetModuleHandleA, GetModuleHandleW, GetProcAddress};
use windows::Win32::UI::HiDpi::{GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
use windows::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows::Win32::UI::Shell::{ITaskbarList3, Shell_NotifyIconW, TaskbarList, NIF_ICON, NIF_TIP, NIM_ADD, NOTIFYICONDATAW};
use windows::Win32::UI::WindowsAndMessaging::*;

thread_local! {
    static MISURA: Cell<(u32, u32)> = const { Cell::new((0, 0)) };
    static MINIMO: Cell<(i32, i32)> = const { Cell::new((400, 300)) };
}
static DETTO: Mutex<(Vec<String>, Option<TcpStream>)> = Mutex::new((Vec::new(), None));
fn dice(t: String) {
    let mut d = DETTO.lock().unwrap();
    d.0.push(t);
    let (v, s) = &mut *d;
    if let Some(s) = s { for r in v.drain(..) { let _ = writeln!(s, "{r}"); } }
}

unsafe extern "system" fn procedura(f: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let (x, y) = ((l.0 & 0xffff) as i16, (l.0 >> 16 & 0xffff) as i16);
    match m {
        // come GPUI: il titolo lo disegna lui, i bordi da cui si allarga restano di Windows
        WM_NCCALCSIZE if w.0 != 0 => { let r = &mut *(l.0 as *mut RECT); r.left += 8; r.right -= 8; r.bottom -= 8; return LRESULT(0) }
        WM_NCHITTEST => {
            let mut r = RECT::default();
            let _ = GetWindowRect(f, &mut r);
            let (x, y) = (x as i32 - r.left, y as i32 - r.top);
            let largo = r.right - r.left;
            return LRESULT(if y < 32 && x > largo - 46 { HTCLOSE } else if y < 32 && x > largo - 92 { HTMAXBUTTON } else if y < 32 && x > largo - 138 { HTMINBUTTON } else if y < 32 { HTCAPTION } else if x < 8 { HTLEFT } else { HTCLIENT } as isize);
        }
        WM_GETMINMAXINFO => { let i = &mut *(l.0 as *mut MINMAXINFO); let (a, b) = MINIMO.get(); i.ptMinTrackSize.x = a; i.ptMinTrackSize.y = b; return LRESULT(0) }
        WM_SIZE => MISURA.set((l.0 as u32 & 0xffff, l.0 as u32 >> 16)),
        WM_LBUTTONDOWN => dice(format!("CLIC {x},{y}")),
        WM_CHAR => dice(format!("SCRITTO {}", char::from_u32(w.0 as u32).unwrap_or('?'))),
        WM_DPICHANGED => { let r = &*(l.0 as *const RECT); let _ = SetWindowPos(f, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER | SWP_NOACTIVATE); return LRESULT(0) }
        WM_PAINT => { let _ = ValidateRect(Some(f), None); return LRESULT(0) }
        WM_CLOSE => { dice("CHIUSO DA SOLO".into()); PostQuitMessage(0); return LRESULT(0) }
        _ => {}
    }
    DefWindowProcW(f, m, w, l)
}

struct Disegno { d: ID3D11Device, c: ID3D11DeviceContext1, s: IDXGISwapChain1, ha: (u32, u32), _tieni: (IDCompositionDevice, IDCompositionTarget, IDCompositionVisual) }
impl Disegno {
    unsafe fn nuovo(f: HWND) -> Result<Self> {
        let (mut d, mut c) = (None, None);
        for come in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] { if D3D11CreateDevice(None, come, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut d), None, Some(&mut c)).is_ok() { break } }
        let (d, c) = (d.unwrap(), c.unwrap().cast()?);
        let x: IDXGIDevice = d.cast()?;
        let fa: IDXGIFactory2 = x.GetAdapter()?.GetParent()?;
        let (l, a) = MISURA.get();
        let (l, a) = (l.max(1), a.max(1));
        let s = fa.CreateSwapChainForComposition(&d, &DXGI_SWAP_CHAIN_DESC1 { Width: l, Height: a, Format: DXGI_FORMAT_B8G8R8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 2, SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL, AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED, ..Default::default() }, None)?;
        let k: IDCompositionDevice = DCompositionCreateDevice(&x)?;
        let (t, v) = (k.CreateTargetForHwnd(f, true)?, k.CreateVisual()?);
        v.SetContent(&s)?;
        t.SetRoot(&v)?;
        k.Commit()?;
        Ok(Disegno { d, c, s, ha: (l, a), _tieni: (k, t, v) })
    }
    /// Blu; un segno verde in alto a sinistra e uno rosso in basso a destra; una striscia bianca che corre.
    unsafe fn disegna(&mut self, n: u64) -> Result<()> {
        let m = MISURA.get();
        if m.0 == 0 || m.1 == 0 { return Ok(()) }
        if m != self.ha { self.s.ResizeBuffers(0, m.0, m.1, DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SWAP_CHAIN_FLAG(0))?; self.ha = m }
        let (l, a) = (m.0 as i32, m.1 as i32);
        let b: ID3D11Texture2D = self.s.GetBuffer(0)?;
        let mut v = None;
        self.d.CreateRenderTargetView(&b, None, Some(&mut v))?;
        let v: ID3D11View = v.unwrap().cast()?;
        let su = (n * 6 % m.1 as u64) as i32;
        for (colore, r) in [([0.0, 0.25, 0.75, 1.0], [0, 0, l, a]), ([1.0, 1.0, 1.0, 1.0], [l / 2, su, l / 2 + 40, su + 12]), ([0.0, 0.8, 0.2, 1.0], [0, 0, 60, 60]), ([0.85, 0.1, 0.1, 1.0], [l - 60, a - 60, l, a])] {
            self.c.ClearView(&v, &colore, Some(&[RECT { left: r[0], top: r[1], right: r[2], bottom: r[3] }]));
        }
        self.s.Present(1, DXGI_PRESENT(0)).ok()
    }
}

fn main() -> Result<()> {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let (manda, arriva) = mpsc::channel();
        let porta: u16 = std::env::var("THECHAT_FINTO_PORTA").ok().and_then(|p| p.parse().ok()).unwrap_or(0);
        std::thread::spawn(move || {
            let Ok(a) = TcpListener::bind(("127.0.0.1", porta)) else { return };
            for s in a.incoming().flatten() {
                DETTO.lock().unwrap().1 = s.try_clone().ok();
                dice("ECCOMI".into());
                for r in BufReader::new(s).lines().map_while(std::result::Result::ok) { if manda.send(r).is_err() { return } }
            }
        });
        if let Some(ms) = std::env::var("THECHAT_FINTO_LENTO").ok().and_then(|v| v.parse().ok()) { std::thread::sleep(Duration::from_millis(ms)) }
        let io = GetModuleHandleW(None)?;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: io.into(), lpszClassName: w!("Zed::Window"), hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        let f = CreateWindowExW(WS_EX_APPWINDOW | WS_EX_NOREDIRECTIONBITMAP, w!("Zed::Window"), w!("Discord finto"), WS_THICKFRAME | WS_SYSMENU | WS_MAXIMIZEBOX | WS_MINIMIZEBOX, 300, 200, 1000, 700, None, None, Some(io.into()), None)?;
        let mut n = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: f, uID: 1, uFlags: NIF_ICON | NIF_TIP, hIcon: LoadIconW(None, IDI_INFORMATION)?, ..Default::default() };
        for (a, b) in n.szTip.iter_mut().zip("Discord finto".encode_utf16()) { *a = b }
        let _ = Shell_NotifyIconW(NIM_ADD, &n);
        let t: ITaskbarList3 = CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)?;
        let mut dis = Disegno::nuovo(f)?;
        let _ = ShowWindow(f, if std::env::args().any(|a| a == "ingrandito") { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL });
        let _ = SetForegroundWindow(f);
        dice(format!("PRONTO {}", f.0 as isize));
        let incasso = |nome: windows::core::PCSTR| GetModuleHandleA(windows::core::s!("thechat_incasso.dll")).ok().and_then(|m| GetProcAddress(m, nome));
        let (mut foto, mut quadri, mut da, mut prima) = (false, 0u64, Instant::now(), RECT::default());
        let (mut ultimo, mut lungo) = (Instant::now(), Duration::ZERO);
        loop {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                if m.message == WM_QUIT { dice("FINITO BENE".into()); return Ok(()) }
                let _ = TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            while let Ok(c) = arriva.try_recv() {
                let (cosa, v) = c.split_once(':').unwrap_or((&c, ""));
                match cosa {
                    "come" => {
                        let mut r = RECT::default();
                        let _ = GetWindowRect(f, &mut r);
                        let s = da.elapsed().as_secs_f64();
                        dice(format!("COME posto={},{},{},{} vista={} fuoco={} davanti={} padrone={} barra={} dpi={} quadri={:.0} lungo={:.0} contenuto={}x{}", r.left, r.top, r.right - r.left, r.bottom - r.top, IsWindowVisible(f).as_bool() as u8, (GetFocus() == f) as u8, (GetForegroundWindow() == f) as u8,
                            GetWindow(f, GW_OWNER).map_or(0, |x| x.0 as isize), (GetWindowLongPtrW(f, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0) as u8, GetDpiForWindow(f), quadri as f64 / s, lungo.as_secs_f64() * 1000.0, MISURA.get().0, MISURA.get().1));
                        (quadri, da, lungo) = (0, Instant::now(), Duration::ZERO);
                    }
                    "minimo" => { let p: Vec<i32> = v.split('x').filter_map(|x| x.parse().ok()).collect(); MINIMO.set((p[0], p[1])); let _ = SetWindowPos(f, None, 0, 0, p[0], p[1], SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE); }
                    "foto" => foto = true,
                    "via-foto" => { foto = false; let _ = PostMessageW(Some(f), WM_KEYDOWN, WPARAM(0x1b), LPARAM(0)); }
                    "tasto" => { let _ = PostMessageW(Some(f), WM_KEYDOWN, WPARAM(0x11), LPARAM(0)); }
                    "pieno" => { let _ = GetWindowRect(f, &mut prima); let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() }; let _ = GetMonitorInfoW(MonitorFromWindow(f, MONITOR_DEFAULTTONEAREST), &mut i); let r = i.rcMonitor; let _ = SetWindowPos(f, None, r.left, r.top, r.right - r.left, r.bottom - r.top, SWP_NOZORDER); }
                    "torna" => { let _ = SetWindowPos(f, None, prima.left, prima.top, prima.right - prima.left, prima.bottom - prima.top, SWP_NOZORDER); }
                    "blocca" => std::thread::sleep(Duration::from_millis(v.parse().unwrap_or(1000))),
                    "chiamato" => { let _ = ShowWindow(f, SW_SHOW); let _ = SetForegroundWindow(f); }
                    "riduci" => { let _ = ShowWindow(f, SW_MINIMIZE); }
                    "allarga" => { let _ = PostMessageW(Some(f), WM_NCLBUTTONUP, WPARAM(HTMAXBUTTON as usize), LPARAM(0)); }
                    "chiudi" => { let _ = PostMessageW(Some(f), WM_NCLBUTTONUP, WPARAM(HTCLOSE as usize), LPARAM(0)); }
                    "bollino" => { let q: i32 = v.parse().unwrap_or(0); let _ = t.SetOverlayIcon(f, if q == 0 { Default::default() } else { LoadIconW(None, IDI_INFORMATION)? }, &HSTRING::from(format!("{q} notifiche"))); }
                    // un programma aperto da un suo collegamento
                    "collegamento" => { if let Ok(p) = std::process::Command::new("ping").args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn() { dice(format!("APERTO {}", p.id())) } }
                    "esci" => PostQuitMessage(0),
                    _ => dice(format!("NON CAPITO {c}")),
                }
            }
            if foto { if let Some(g) = incasso(windows::core::s!("thechat_visore")) { g(); } }
            if IsWindowVisible(f).as_bool() {
                dis.disegna(quadri)?;
                lungo = lungo.max(ultimo.elapsed());
                quadri += 1;
            } else { std::thread::sleep(Duration::from_millis(15)) }
            ultimo = Instant::now();
        }
    }
}
