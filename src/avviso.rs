//! L'AVVISO per un messaggio nuovo. Su Windows lo mostra il motore: il fumetto di un'icona nell'area di notifica, che c'e'
//! solo finche' c'e' un avviso da vedere, con un filo suo e il suo giro di messaggi. Sul Mac un processo senza pacchetto non
//! puo': lo mostra la finestra, che lo riceve da `/attendi`. Il clic apre la chat.
//! PROVE: con `THECHAT_AVVISI` (un file) ogni avviso diventa una riga JSON e non si vede niente.
use std::io::Write;

use crate::json::{self, Object};

/// Vero se siamo in una prova: l'avviso e' finito nel file.
pub fn nel_file(titolo: &str, testo: &str, suono: bool) -> bool {
    let Some(file) = std::env::var_os("THECHAT_AVVISI").filter(|v| !v.is_empty()) else { return false };
    let riga = json::compact(&Object::new().with("titolo", titolo).with("testo", testo).with("suono", suono).into());
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(file) { let _ = writeln!(f, "{riga}"); }
    true
}

#[cfg(windows)]
pub use fumetto::mostra;

#[cfg(windows)]
mod fumetto {
    use std::sync::{mpsc, Mutex, OnceLock};

    use windows::core::{w, PCWSTR};
    use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_NONE, NIIF_NOSOUND, NIM_ADD, NIM_DELETE, NIN_BALLOONTIMEOUT, NIN_BALLOONUSERCLICK, NOTIFYICONDATAW};
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, LoadIconW, PostMessageW, RegisterClassW, HWND_MESSAGE, IDI_APPLICATION, MSG, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WNDCLASSW,
    };

    const DALL_ICONA: u32 = WM_APP + 1;
    const NUOVO: u32 = WM_APP + 2;

    struct Avviso { titolo: String, testo: String, suono: bool, clic: Box<dyn Fn() + Send> }

    static NASCOSTA: OnceLock<Option<isize>> = OnceLock::new();
    static ULTIMO: Mutex<Option<Avviso>> = Mutex::new(None);

    pub fn mostra(titolo: &str, testo: &str, suono: bool, clic: impl Fn() + Send + 'static) {
        if super::nel_file(titolo, testo, suono) { return }
        *ULTIMO.lock().unwrap_or_else(|e| e.into_inner()) = Some(Avviso { titolo: titolo.into(), testo: testo.into(), suono, clic: Box::new(clic) });
        if let Some(h) = NASCOSTA.get_or_init(nasci) {
            // SAFETY: la finestra vive quanto il processo.
            unsafe { let _ = PostMessageW(Some(HWND(*h as *mut _)), NUOVO, WPARAM(0), LPARAM(0)); }
        }
    }

    fn nasci() -> Option<isize> {
        let (manda, ricevi) = mpsc::channel();
        std::thread::spawn(move || {
            const CLASSE: PCWSTR = w!("THE CHAT avvisi");
            // SAFETY: classe e nomi valgono per sempre; il giro dei messaggi sta nello stesso filo della finestra.
            unsafe {
                let programma: HINSTANCE = GetModuleHandleW(None).map(Into::into).unwrap_or_default();
                RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(procedura), hInstance: programma, lpszClassName: CLASSE, ..Default::default() });
                let h = CreateWindowExW(WINDOW_EX_STYLE(0), CLASSE, CLASSE, WINDOW_STYLE(0), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(programma), None).ok();
                let _ = manda.send(h.map(|h| h.0 as isize));
                let mut m = MSG::default();
                while h.is_some() && GetMessageW(&mut m, None, 0, 0).0 > 0 { DispatchMessageW(&m); }
            }
        });
        ricevi.recv().ok().flatten()
    }

    fn scrivi(campo: &mut [u16], testo: &str) {
        let posto = campo.len() - 1;
        let mut dove = 0;
        for c in testo.chars() {
            if dove + c.len_utf16() > posto { break }
            dove += c.encode_utf16(&mut campo[dove..]).len();
        }
    }

    unsafe extern "system" fn procedura(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        let mut d = NOTIFYICONDATAW { cbSize: size_of::<NOTIFYICONDATAW>() as u32, hWnd: h, uID: 1, ..Default::default() };
        match m {
            NUOVO => {
                let u = ULTIMO.lock().unwrap_or_else(|e| e.into_inner());
                let Some(a) = u.as_ref() else { return LRESULT(0) };
                d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_INFO;
                d.uCallbackMessage = DALL_ICONA;
                d.dwInfoFlags = if a.suono { NIIF_NONE } else { NIIF_NOSOUND };
                scrivi(&mut d.szTip, if cfg!(feature = "discord") { "THE CHAT with Discord" } else { "THE CHAT" });
                scrivi(&mut d.szInfoTitle, &a.titolo);
                scrivi(&mut d.szInfo, if a.testo.is_empty() { " " } else { &a.testo });
                // SAFETY: l'icona e' una risorsa del programma (la 1, messa da build.rs) o quella di serie di Windows.
                unsafe {
                    let mio = GetModuleHandleW(None).map(Into::into).ok();
                    d.hIcon = LoadIconW(mio, PCWSTR(1 as *const u16)).or_else(|_| LoadIconW(None, IDI_APPLICATION)).unwrap_or_default();
                    // tolta e rimessa: il fumetto nuovo prende il posto di quello di prima
                    let _ = Shell_NotifyIconW(NIM_DELETE, &d);
                    let _ = Shell_NotifyIconW(NIM_ADD, &d);
                }
                LRESULT(0)
            }
            DALL_ICONA => {
                let cosa = l.0 as u32 & 0xffff;
                if cosa == NIN_BALLOONUSERCLICK || cosa == NIN_BALLOONTIMEOUT {
                    // SAFETY: `d` vale per tutta la chiamata.
                    unsafe { let _ = Shell_NotifyIconW(NIM_DELETE, &d); }
                    let a = ULTIMO.lock().unwrap_or_else(|e| e.into_inner()).take();
                    if let (true, Some(a)) = (cosa == NIN_BALLOONUSERCLICK, a) { (a.clic)() }
                }
                LRESULT(0)
            }
            // SAFETY: gli stessi parametri dati da Windows.
            _ => unsafe { DefWindowProcW(h, m, w, l) },
        }
    }
}
