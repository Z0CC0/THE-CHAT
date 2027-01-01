//! CIO' CHE LA FINESTRA CHIEDE A MACOS, come `sistema.rs` a Windows. Il lavoro vero e' in `mac.m`.
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use slint::platform::{Key, WindowEvent};
use slint::winit_030::{winit, WinitWindowAccessor};
use slint::ComponentHandle;
use the_chat::json::{Object, Value};
use the_chat::lingua::{self, tr};
use the_chat::trf;

use crate::{prove, Copiato, Principale};

extern "C" {
    fn mac_parti(racconta: extern "C" fn(c_int, i64, i64), vista: *mut c_void, in_prova: bool);
    fn mac_menu(testi: *const *const c_char);
    fn mac_voci() -> *mut c_char;
    fn mac_davanti() -> bool;
    fn mac_mostra();
    fn mac_nascondi();
    fn mac_fine() -> !;
    fn mac_avviso(titolo: *const c_char, testo: *const c_char, suono: bool, a: i64, b: i64);
    fn mac_togli_avviso(a: i64, b: i64);
    fn mac_togli_avvisi();
    fn mac_scegli(nome: *const c_char) -> *mut c_char;
    fn mac_da_internet(p: *const c_char);
    fn mac_apri(p: *const c_char);
    fn mac_mostra_file(p: *const c_char);
    fn mac_sito(u: *const c_char);
    fn mac_tasto(codice: c_int, testo: *const c_char, con: c_int);
    fn mac_come() -> c_int;
    fn mac_copiato(dati: *mut *mut u8, quanti: *mut usize) -> c_int;
    fn mac_copia(percorso: *const c_char, che: c_int);
    fn mac_appunti_finti();
    fn mac_appunti(visto: *mut i64) -> *mut c_char;
    fn free(p: *mut c_void);
}

fn c(t: impl AsRef<[u8]>) -> CString { CString::new(t.as_ref().iter().copied().filter(|b| *b != 0).collect::<Vec<_>>()).unwrap_or_default() }
pub fn mio(p: *mut c_char) -> Option<String> {
    if p.is_null() { return None }
    let t = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
    unsafe { free(p.cast()) };
    Some(t)
}

// ---- la finestra

/// I pallini e gli angoli sono quelli di macOS; il contenuto arriva fin sotto la barra del titolo.
pub fn cornice_del_mac() -> Result<(), slint::PlatformError> {
    use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS, WindowAttributesExtMacOS};
    let scelto = std::env::var("SLINT_BACKEND").unwrap_or_default();
    // i menu li fa `mac.m`
    let mut giro = winit::event_loop::EventLoop::with_user_event();
    giro.with_default_menu(false);
    let b = slint::BackendSelector::new().backend_name("winit".into()).renderer_name(scelto.strip_prefix("winit-").unwrap_or("skia-software").into());
    if prove::in_prova() {
        unsafe { mac_appunti_finti() }
        // una prova non si prende la tastiera, e non compare nel Dock
        giro.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false);
    }
    b.with_winit_event_loop_builder(giro).with_winit_window_attributes_hook(|a| {
        // sta fuori dallo schermo: con la cornice macOS la riporterebbe dentro
        if prove::in_prova() {
            let a = a.with_decorations(false).with_active(false);
            // per misurarla visibile: sopra le altre, senza prendere tastiera ne' clic
            if let Some((x, y)) = prove::sullo_schermo() { return a.with_position(winit::dpi::LogicalPosition::new(x, y)).with_window_level(winit::window::WindowLevel::AlwaysOnTop) }
            return a.with_position(winit::dpi::LogicalPosition::new(-20_000.0, -20_000.0))
        }
        a.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true)
    }).select()
}

/// La finestra di una misura si vede, ma i clic la attraversano.
pub fn passa_i_clic(f: &slint::Window) { f.with_winit_window(|w| { let _ = w.set_cursor_hittest(false); }); }

/// La modalita' parca dell'allocatore di macOS: la finestra pesa un terzo in meno. Si legge solo all'avvio, percio' il
/// programma si rilancia una volta al posto di se stesso, prima di aprire qualsiasi cosa. Il motore la eredita. Dal Dock la
/// mette gia' `LSEnvironment`, e non serve.
pub fn parca() {
    use std::os::unix::process::CommandExt;
    const V: &str = "MallocSpaceEfficient";
    if std::env::var_os(V).is_some() { return }
    if let Ok(io) = std::env::current_exe() { let _ = Command::new(io).args(std::env::args_os().skip(1)).env(V, "1").exec(); }
}

/// I menu nella lingua di adesso, nell'ordine di `mac.m`.
pub fn menu() {
    let app = "THE CHAT";
    // «Annulla» qui e' tornare indietro di un passo, altrove e' lasciar perdere
    let annulla = if lingua::italiano() { "Annulla" } else { "Undo" };
    let t = [trf!("Apri {}", app), trf!("Esci da {}", app), trf!("Nascondi {}", app), tr("Modifica").into(), annulla.into(), tr("Ripristina").into(), tr("Taglia").into(), tr("Copia").into(), tr("Incolla").into(), tr("Seleziona tutto").into(), tr("Finestra").into(), tr("Contrai").into(), tr("Chiudi").into()].map(c);
    unsafe { mac_menu(t.each_ref().map(|x| x.as_ptr()).as_ptr()) }
}
/// Per le prove.
pub fn voci() -> String { mio(unsafe { mac_voci() }).unwrap_or_default() }

/// Menu, avvisi, chiusura: appena la finestra di macOS c'e'.
pub fn parti(ui: &Principale) {
    let w = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(5), move || {
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let Some(ui) = w.upgrade() else { return };
        let vista = ui.window().with_winit_window(|w| w.window_handle().ok().and_then(|h| if let RawWindowHandle::AppKit(a) = h.as_raw() { Some(a.ns_view.as_ptr()) } else { None })).flatten();
        let Some(vista) = vista else { return parti(&ui) };
        menu();
        unsafe { mac_parti(racconta, vista, prove::in_prova()) }
        #[cfg(feature = "discord")]
        crate::discord::parti(&ui, vista);
    });
}

extern "C" fn racconta(cosa: c_int, a: i64, b: i64) {
    match cosa {
        1 => guardato(),
        2 => { crate::con(|f, ui| f.apri_da_fuori(ui, a, b)); }
        3 => crate::chiudi(),
        4 => { let ui = crate::con(|_, ui| ui.clone_strong()); if let Some(ui) = ui { tasti(&ui, a as u8 as char, b & 1 != 0, b & 2 != 0) } }
        _ => { let ui = crate::con(|_, ui| ui.clone_strong()); if let Some(ui) = ui { let _ = ui.show(); unsafe { mac_mostra() } guardato() } }
    }
}

/// Una voce di «Modifica»: per Slint e' la sua scorciatoia.
pub fn tasti(ui: &Principale, lettera: char, maiuscolo: bool, premuto: bool) {
    let f = ui.window();
    let (cmd, maiusc): (slint::SharedString, slint::SharedString) = (Key::Control.into(), Key::Shift.into());
    let giu = |t: &slint::SharedString| f.dispatch_event(WindowEvent::KeyPressed { text: t.clone() });
    let su = |t: &slint::SharedString| f.dispatch_event(WindowEvent::KeyReleased { text: t.clone() });
    let t = lettera.to_string().into();
    if !premuto { giu(&cmd); if maiuscolo { giu(&maiusc) } }
    giu(&t);
    su(&t);
    if !premuto { if maiuscolo { su(&maiusc) } su(&cmd) }
}

pub fn angoli_tondi(_: &Principale) {}
static FAI: Mutex<Option<fn()>> = Mutex::new(None);
fn guardato() { let f = *FAI.lock().unwrap_or_else(|e| e.into_inner()); if let Some(f) = f { f() } }
pub fn al_cambio_di_finestra(fai: fn()) { *FAI.lock().unwrap_or_else(|e| e.into_inner()) = Some(fai); }

/// In una prova lo dice la prova: 0 niente, 1 no, 2 si'.
static FINTO: AtomicU8 = AtomicU8::new(0);
pub fn fingi_davanti(si: bool) { FINTO.store(1 + u8::from(si), Ordering::Relaxed); guardato() }
/// L'ultima risposta del filo dell'interfaccia: chi fa girare le gif e' un altro.
static DAVANTI: AtomicU8 = AtomicU8::new(0);
extern "C" { fn pthread_main_np() -> c_int; }
pub fn in_primo_piano() -> bool {
    match FINTO.load(Ordering::Relaxed) { 0 => {} f => return f == 2 }
    if unsafe { pthread_main_np() } != 0 { DAVANTI.store(u8::from(unsafe { mac_davanti() }), Ordering::Relaxed) }
    DAVANTI.load(Ordering::Relaxed) != 0
}

/// Una sola la tiene macOS: aprendo di nuovo l'app torna davanti quella che c'e'.
pub fn unica() -> bool { true }

/// «Resta collegato»: via la finestra, resta l'icona nella barra dei menu.
pub fn nascondi(ui: &Principale) {
    let _ = ui.hide();
    unsafe { mac_nascondi() }
}

// ---- il motore

static MOTORE: Mutex<Option<Child>> = Mutex::new(None);

pub fn avvia_motore() {
    let exe = std::env::current_exe().unwrap_or_default().with_file_name("thechat-engine");
    let mut m = MOTORE.lock().unwrap_or_else(|e| e.into_inner());
    if m.as_mut().is_some_and(|m| matches!(m.try_wait(), Ok(None))) || crate::CHIUDO.load(Ordering::Relaxed) { return }
    *m = Command::new(exe).env("THECHAT_FINESTRA", "1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok();
}

/// Aspetta che il motore sia finito davvero: chiude con garbo i due database, al massimo in una ventina di secondi. Se non ha
/// sentito non ha niente da chiudere.
pub fn aspetta_il_motore(sentito: bool) {
    let mut m = MOTORE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = m.as_mut() else { return };
    let fine = Instant::now() + Duration::from_secs(if sentito { 25 } else { 0 });
    while matches!(m.try_wait(), Ok(None)) {
        if Instant::now() > fine { let _ = m.kill(); let _ = m.wait(); return }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// La fine del processo, da qualunque filo.
pub fn fine() -> ! { unsafe { mac_fine() } }

// ---- gli avvisi: li decide il motore (`/attendi`, campo `avvisi`)

pub fn avvisa(a: &Object) {
    let t = |k: &str| a.get(k).and_then(Value::as_str).unwrap_or("");
    let n = |k: &str| a.get(k).and_then(Value::as_integer).unwrap_or(0);
    if prove::annota("avviso", &format!("{} | {}", t("titolo"), t("testo"))) { return }
    unsafe { mac_avviso(c(t("titolo")).as_ptr(), c(t("testo")).as_ptr(), matches!(a.get("suono"), Some(Value::Bool(true))), n("chat"), n("argomento")) }
}
pub fn togli_avviso(chat: i64, argomento: i64) { if !prove::in_prova() { unsafe { mac_togli_avviso(chat, argomento) } } }
pub fn togli_avvisi() { if !prove::in_prova() { unsafe { mac_togli_avvisi() } } }

// ---- i file

pub fn scegli_file() -> Option<String> { if prove::annota("scegli", "") { None } else { mio(unsafe { mac_scegli(std::ptr::null()) }) } }
pub fn scegli_dove(nome: &str) -> Option<String> { if prove::annota("salva", nome) { None } else { mio(unsafe { mac_scegli(c(nome).as_ptr()) }) } }

/// Cio' che e' stato copiato. Un file vince su tutto; il testo vince sull'immagine: Word ed Excel danno tutti e due.
pub fn copiato() -> Copiato {
    let (mut p, mut quanti) = (std::ptr::null_mut(), 0);
    let che = unsafe { mac_copiato(&mut p, &mut quanti) };
    if p.is_null() { return Copiato::Altro }
    // SAFETY: `mac_copiato` ha dato `quanti` byte, da liberare.
    let b = unsafe { let b = std::slice::from_raw_parts(p, quanti).to_vec(); free(p.cast()); b };
    if che == 1 { Copiato::File(String::from_utf8_lossy(&b).lines().map(str::to_owned).collect()) } else { Copiato::Png(b) }
}
/// Per le prove: mette negli appunti finti un file (1), la sua immagine in PNG (2) o in TIFF (3).
pub fn copia(p: &str, che: i32) { unsafe { mac_copia(c(p).as_ptr(), che) } }

fn percorso(p: &Path) -> CString { c(p.as_os_str().as_bytes()) }
fn nome(p: &Path) -> String { p.file_name().unwrap_or_default().to_string_lossy().into_owned() }
pub fn da_internet(p: &Path) { unsafe { mac_da_internet(percorso(p).as_ptr()) } }

pub fn mostra_nella_cartella(p: &Path) { if p.is_file() && !prove::annota("cartella", &nome(p)) { unsafe { mac_mostra_file(percorso(p).as_ptr()) } } }

/// Foto, video, audio e documenti senza macro si aprono col programma di macOS. Tutto il resto si mostra nella sua
/// cartella: un file arrivato in una chat puo' essere un programma, e non deve partire con un clic.
pub fn apri_file(p: &Path) {
    const DA_APRIRE: [&str; 21] = ["jpg", "jpeg", "png", "webp", "gif", "mp4", "mov", "webm", "mp3", "m4a", "ogg", "oga", "pdf", "txt", "csv", "docx", "xlsx", "pptx", "odt", "ods", "zip"];
    if !p.is_file() { return }
    da_internet(p);
    if !p.extension().is_some_and(|e| DA_APRIRE.iter().any(|x| e.eq_ignore_ascii_case(x))) { return mostra_nella_cartella(p) }
    if !prove::annota("apri", &nome(p)) { unsafe { mac_apri(percorso(p).as_ptr()) } }
}

/// Col browser predefinito. Solo indirizzi web: niente file, programmi o altri schemi.
pub fn apri_sito(url: &str) {
    if !["http://", "https://"].iter().any(|h| url.get(..h.len()).is_some_and(|x| x.eq_ignore_ascii_case(h))) { return }
    if !prove::annota("browser", url) { unsafe { mac_sito(c(url).as_ptr()) } }
}

/// Per le prove: un tasto come lo manda macOS, e com'e' messa la finestra.
pub fn tasto(codice: i32, testo: &str, con: i32) { unsafe { mac_tasto(codice, c(testo).as_ptr(), con) } }
pub fn come() -> String { let c = unsafe { mac_come() }; format!("attiva={} vista={} icona={} dock={}", c & 1 != 0, c & 2 != 0, c & 4 != 0, c & 8 != 0) }

/// Gli appunti finti di una prova, se sono cambiati.
pub fn appunti(visto: &mut i64) -> Option<String> { mio(unsafe { mac_appunti(visto) }) }
