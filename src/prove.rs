//! PROVE, senza mostrare la finestra: `--gesti "<ms>:<gesto>:<cosa>;…"`, l'ultimo e' `esci:`. Sul Mac con `--gesti -` arrivano da stdin,
//! uno per riga e senza i millisecondi (`prove/finestra.py`), e cio' che uscirebbe dall'app si scrive su stdout e non succede.
//! clic:x,y  doppio:x,y  premi:x,y  muovi:x,y  molla:x,y  scelto:nota (scrive chi ha il testo scelto)  dove:nota (che pezzo di storia c'e' e quali reazioni)  guarda: (come se la finestra fosse in primo piano)  suona:nota (l'audio e la registrazione)  ctrl:c  destro:x,y  rotella:x,y,quanto  tasti:testo  invio:  a-capo:  maiusc-ins:  esc:  freccia:destra  allega:file  misura:1280x760  foto:file.png  esci:
//! allegato:nota (cosa c'e' sopra la casella)  rispondi: (all'ultimo messaggio)
//! Solo sul Mac: copia:1,file (1 il file negli appunti finti, 2 la sua immagine in PNG, 3 in TIFF)  trascina:x,y,x,y  cancella:  spazio:  sopra:x,y  davanti:si  avviso:chat,argomento  menu:lettera (Cmd e quella)  voci: (la barra dei menu)  vero:codice,testo (un tasto di macOS)  come:  nascondi:  stato:  posto:id  dice:  video:
use std::time::Duration;

use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::ComponentHandle;

use crate::Principale;

/// La finestra di una prova non e' mai in primo piano: cio' che si muove si muove lo stesso.
/// `THECHAT_PROVA_VERA`: i gesti si fanno, ma sulla finestra com'e' davvero, sullo schermo.
pub fn in_prova() -> bool { std::env::args().any(|a| a == "--gesti") && !vera() }
#[cfg(all(windows, feature = "discord"))]
pub fn coi_gesti() -> bool { std::env::args().any(|a| a == "--gesti") }
fn vera() -> bool { std::env::var_os("THECHAT_PROVA_VERA").is_some() }

/// `THECHAT_PROVA_SCHERMO=x,y`: dove mostrarla davvero, per pesarla.
pub fn sullo_schermo() -> Option<(f64, f64)> { let v = std::env::var("THECHAT_PROVA_SCHERMO").ok()?; let (x, y) = v.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) }

/// Salva in un PNG cio' che la finestra sta disegnando.
fn foto(ui: &Principale, file: &str) -> Result<(), Box<dyn std::error::Error>> {
    let i = ui.window().take_snapshot()?;
    let mut p = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(file)?), i.width(), i.height());
    p.set_color(png::ColorType::Rgba);
    p.set_depth(png::BitDepth::Eight);
    p.write_header()?.write_image_data(i.as_bytes())?;
    Ok(())
}

/// In una prova sul Mac cio' che uscirebbe dall'app si scrive, e non succede.
#[cfg(target_os = "macos")]
pub fn annota(cosa: &str, v: &str) -> bool {
    if in_prova() || matches!(cosa, "stato" | "come") { println!("{cosa}: {v}") }
    in_prova()
}
/// La persona finta sta guardando la finestra: cio' che c'e' davanti si segna letto.
pub static GUARDA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn gesti(ui: &Principale, gesti: &str) {
    // disegnata davvero, ma fuori dallo schermo: per pesarla, e sul Mac per collaudarla
    if vera() { let _ = ui.show(); }
    else if gesti == "-" || std::env::var_os("THECHAT_PROVA_VISTA").is_some() {
        let _ = ui.show();
        let attiva = gesti == "-";
        for ms in [30, 200, 1500] {
            let w = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(ms), move || {
                let w = w.unwrap();
                let f = w.window();
                #[cfg(target_os = "macos")]
                if sullo_schermo().is_some() { crate::sistema::passa_i_clic(f) }
                if sullo_schermo().is_none() && f.position().x > -10_000 { let _ = w.hide(); eprintln!("finestra finita sullo schermo: nascosta") }
                if ms == 200 { f.set_size(slint::LogicalSize::new(1280.0, 760.0)) }
                if ms == 200 && attiva { let _ = f.dispatch_event(WindowEvent::WindowActiveChanged(true)); }
                if ms == 1500 {
                    if std::env::var_os("THECHAT_PROVA_ATTIVA").is_some() { let _ = f.dispatch_event(WindowEvent::WindowActiveChanged(true)); }
                    eprintln!("finestra: {:?} {:?} scala {}", f.position(), f.size(), f.scale_factor());
                }
            });
        }
    } else { ui.window().set_size(slint::PhysicalSize::new(1280, 760)) }
    #[cfg(target_os = "macos")]
    if gesti == "-" { return mac::ascolta(ui) }
    #[cfg(all(windows, feature = "discord"))]
    if gesti == "-" {
        crate::discord::appena_c_e(ui);
        let w = ui.as_weak();
        std::thread::spawn(move || {
            for r in std::io::stdin().lines().map_while(Result::ok) { let w = w.clone(); let _ = slint::invoke_from_event_loop(move || { let (tipo, cosa) = r.split_once(':').unwrap_or((&r, "")); if let Some(ui) = w.upgrade() { fai(&ui, tipo, cosa) } }); }
            let _ = slint::invoke_from_event_loop(crate::chiudi);
        });
        return
    }
    for g in gesti.split(';').filter(|g| !g.trim().is_empty()) {
        let mut p = g.trim().splitn(3, ':');
        let (Some(ms), Some(tipo), cosa) = (p.next().and_then(|q| q.parse().ok()), p.next().map(str::to_owned), p.next().unwrap_or("").to_owned()) else { eprintln!("gesto non capito: {g}"); continue };
        let w = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(ms), move || fai(&w.unwrap(), &tipo, &cosa));
    }
}

fn fai(ui: &Principale, tipo: &str, cosa: &str) {
    let f = ui.window();
    let numeri: Vec<f32> = cosa.split([',', 'x']).filter_map(|x| x.parse().ok()).collect();
    let tasto = |text: slint::SharedString| { f.dispatch_event(WindowEvent::KeyPressed { text: text.clone() }); f.dispatch_event(WindowEvent::KeyReleased { text }); };
    match (tipo, &numeri[..]) {
        ("clic", [x, y]) => {
            let (position, button) = (slint::LogicalPosition::new(*x, *y), PointerEventButton::Left);
            f.dispatch_event(WindowEvent::PointerMoved { position });
            f.dispatch_event(WindowEvent::PointerPressed { position, button });
            f.dispatch_event(WindowEvent::PointerReleased { position, button });
        }
        ("doppio", [x, y]) => for _ in 0..2 {
            let (position, button) = (slint::LogicalPosition::new(*x, *y), PointerEventButton::Left);
            f.dispatch_event(WindowEvent::PointerPressed { position, button });
            f.dispatch_event(WindowEvent::PointerReleased { position, button });
        },
        ("premi", [x, y]) => { let position = slint::LogicalPosition::new(*x, *y); f.dispatch_event(WindowEvent::PointerMoved { position }); f.dispatch_event(WindowEvent::PointerPressed { position, button: PointerEventButton::Left }) }
        ("muovi", [x, y]) => f.dispatch_event(WindowEvent::PointerMoved { position: slint::LogicalPosition::new(*x, *y) }),
        ("molla", [x, y]) => f.dispatch_event(WindowEvent::PointerReleased { position: slint::LogicalPosition::new(*x, *y), button: PointerEventButton::Left }),
        ("dove", _) => { crate::con(|f, ui| { let s = ui.global::<crate::Stato>(); println!("{cosa}: {}", the_chat::json::compact(&the_chat::json::Object::new().with("righe", f.messaggi.len()).with("primo", f.messaggi.first().map_or("", |m| m.testo.as_str())).with("ultimo", f.messaggi.last().map_or("", |m| m.testo.as_str())).with("staccata", s.get_staccata()).with("fondo", s.get_fondo()).with("cima", !s.get_altri_vecchi()).with("reazioni", slint::Model::iter(&s.get_reazioni()).map(|e| e.to_string()).collect::<Vec<_>>()).with("perche", s.get_reazioni_perche().as_str()).with("avviso", s.get_avviso().as_str()).with("foto", f.foto.len()).into())) }); }
        #[cfg(all(windows, feature = "discord"))]
        ("discord", _) => { let s = ui.global::<crate::Stato>(); println!("discord: {} vista={} vestito={} stato-ui={} non-letti={} serve={}x{}", crate::discord::come(), s.get_vista().as_str(), s.get_discord_vestito() as u8, s.get_discord_stato(), s.get_non_letti_discord(), s.get_discord_largo(), s.get_discord_alto()) }
        #[cfg(all(windows, feature = "discord"))]
        ("vista", _) => ui.global::<crate::Stato>().set_vista(cosa.into()),
        #[cfg(all(windows, feature = "discord"))]
        ("discord-fai", _) => ui.global::<crate::Stato>().invoke_discord_fai(cosa.parse().unwrap_or(0)),
        ("guarda", _) => GUARDA.store(true, std::sync::atomic::Ordering::Relaxed),
        ("suona", _) => { let s = ui.global::<crate::Stato>(); println!("{cosa}: suona={:?} corre={} punto={:.2} tempo={:?} veloce={} registra={} detto={:?} avviso={:?}", s.get_suona().as_str(), s.get_suona_corre(), s.get_suona_punto(), s.get_suona_tempo().as_str(), s.get_suona_veloce(), s.get_registra(), s.get_registra_tempo().as_str(), s.get_avviso().as_str()) }
        ("scelto", _) => { let s = ui.global::<crate::Stato>(); println!("{cosa}: scelto={:?} bozza={:?}", s.get_scelto().as_str(), s.get_bozza().as_str()) }
        ("rispondi", _) => { crate::con(|f, ui| if let Some(id) = f.messaggi.last().and_then(|m| m.id.parse().ok()) { f.su_messaggio(ui, id, "rispondi") }); }
        ("allegato", _) => { let s = ui.global::<crate::Stato>(); println!("{cosa}: {}", the_chat::json::compact(&the_chat::json::Object::new().with("sopra", s.get_sopra_casella().as_str()).with("foto", s.get_sopra_ha_foto()).with("bozza", s.get_bozza().as_str()).with("avviso", s.get_avviso().as_str()).into())) }
        ("ctrl", _) => {
            let m: slint::SharedString = Key::Control.into();
            f.dispatch_event(WindowEvent::KeyPressed { text: m.clone() });
            tasto(cosa.into());
            f.dispatch_event(WindowEvent::KeyReleased { text: m });
        }
        ("destro", [x, y]) => {
            let (position, button) = (slint::LogicalPosition::new(*x, *y), PointerEventButton::Right);
            f.dispatch_event(WindowEvent::PointerMoved { position });
            f.dispatch_event(WindowEvent::PointerPressed { position, button });
            f.dispatch_event(WindowEvent::PointerReleased { position, button });
        }
        ("rotella", [x, y, q]) => f.dispatch_event(WindowEvent::PointerScrolled { position: slint::LogicalPosition::new(*x, *y), delta_x: 0.0, delta_y: *q }),
        ("tasti", _) => cosa.chars().for_each(|c| tasto(c.to_string().into())),
        ("invio", _) => tasto(Key::Return.into()),
        ("allega", _) => { crate::con(|f, ui| f.allega(ui, cosa.to_owned())); }
        ("esc", _) => tasto(Key::Escape.into()),
        ("freccia", _) => tasto(if cosa == "destra" { Key::RightArrow } else { Key::LeftArrow }.into()),
        ("a-capo" | "maiusc-ins", _) => {
            let m: slint::SharedString = Key::Shift.into();
            f.dispatch_event(WindowEvent::KeyPressed { text: m.clone() });
            tasto(if tipo == "a-capo" { Key::Return } else { Key::Insert }.into());
            f.dispatch_event(WindowEvent::KeyReleased { text: m });
        }
        ("misura", [x, y]) => f.set_size(slint::PhysicalSize::new(*x as u32, *y as u32)),
        ("foto", _) => if let Err(e) = foto(ui, cosa) { eprintln!("foto: {e}") },
        // su un altro desktop di Windows, per misurare quanto pesa disegnare: vedi prove/peso.py
        #[cfg(windows)]
        ("mostra", _) => { let _ = ui.show(); }
        ("esci", _) => crate::chiudi(),
        #[cfg(target_os = "macos")]
        _ => mac::fai(ui, tipo, cosa, &numeri),
        #[cfg(not(target_os = "macos"))]
        _ => eprintln!("gesto non capito: {tipo}:{cosa}"),
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::Cell;
    use std::sync::atomic::Ordering;
    use std::time::Duration;

    use slint::platform::{Key, PointerEventButton, WindowEvent};
    use slint::{ComponentHandle, Model};
    use the_chat::json::{self, Object, Value};

    use super::annota;
    use crate::{filmato, sistema, Principale, Stato};

    thread_local! { static VISTO: Cell<i64> = const { Cell::new(0) }; static LEGGO: Cell<bool> = const { Cell::new(false) }; }

    pub fn ascolta(ui: &Principale) {
        let w = ui.as_weak();
        std::thread::spawn(move || {
            for r in std::io::stdin().lines().map_while(Result::ok) {
                let w = w.clone();
                let _ = slint::invoke_from_event_loop(move || { let (tipo, cosa) = r.split_once(':').unwrap_or((&r, "")); if let Some(ui) = w.upgrade() { super::fai(&ui, tipo, cosa) } });
            }
            let _ = slint::invoke_from_event_loop(crate::chiudi);   // chi provava non c'e' piu'
        });
        // cio' che finisce negli appunti, che in una prova sono finti
        let t = Box::leak(Box::new(slint::Timer::default()));
        let w = ui.as_weak();
        t.start(slint::TimerMode::Repeated, Duration::from_millis(60), move || {
            if !LEGGO.get() { if let Some(t) = appunti() { annota("copia", &t); } }
            // fuori dallo schermo macOS non da' il ritmo, e Slint non disegnerebbe mai: cio' che compare si costruisce disegnando
            if let Some(ui) = w.upgrade() { let _ = ui.window().take_snapshot(); }
        });
    }

    fn appunti() -> Option<String> { VISTO.with(|v| { let mut n = v.get(); let t = sistema::appunti(&mut n); v.set(n); t }) }
    /// Due volte: Slint fa cio' che segue a un cambiamento dopo i timer, non prima.
    fn poi(ui: &Principale, ms: u64, f: impl FnOnce(&Principale) + 'static) {
        let w = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(ms), move || slint::Timer::single_shot(Duration::from_millis(ms), move || f(&w.unwrap())));
    }

    fn stato(ui: &Principale, scelto: &str) -> String {
        let s = ui.global::<Stato>();
        let t = |t: slint::SharedString| Value::from(t.as_str());
        let chat: Vec<Value> = s.get_chat().iter().map(|c| Object::new().with("id", t(c.id)).with("nome", t(c.nome)).with("ultimo", t(c.ultimo)).with("bozza", c.bozza).with("non_letti", c.non_letti as i64).with("fissata", c.fissata).with("silenziata", c.silenziata).into()).collect();
        let messaggi: Vec<Value> = s.get_messaggi().iter().map(|m| Object::new().with("id", t(m.id)).with("testo", t(m.testo)).with("mio", m.mio).with("autore", t(m.autore)).with("risposta", t(m.risposta)).with("file", t(m.file)).with("sotto", t(m.sotto_file)).with("segno", t(m.segno)).with("foto", m.ha_foto).with("ora", t(m.ora)).with("stato", m.stato as i64).with("reazioni", t(m.reazioni)).with("fissato", m.fissato).into()).collect();
        let inoltra: Vec<Value> = if s.get_inoltra().is_empty() { Vec::new() } else { s.get_inoltra_chat().iter().map(|c| t(c.nome)).collect() };
        json::compact(&Object::new().with("servizio", s.get_servizio() as i64).with("vista", t(s.get_vista())).with("passo", t(s.get_passo())).with("errore", t(s.get_passo_errore())).with("qr", s.get_ha_qr()).with("luogo", t(s.get_luogo())).with("vuoto", t(s.get_elenco_vuoto()))
            .with("archiviate", s.get_archiviate() as i64).with("ridotta", s.get_barra_ridotta()).with("chat", chat).with("aperta", t(s.get_aperta())).with("nome", if s.get_aperta().is_empty() { "".into() } else { t(s.get_aperta_nome()) }).with("sotto", t(s.get_aperta_sotto())).with("scrive", t(s.get_bozza())).with("sopra", t(s.get_sopra_casella()))
            .with("avviso", t(s.get_avviso())).with("menu", !s.get_menu().is_empty()).with("inoltra", inoltra).with("gira", t(s.get_gira())).with("scelto", scelto).with("cursore", !s.get_cursore().is_empty()).with("visto", s.get_visore()).with("pronto", s.get_visore_pronto()).with("video", s.get_visore_video())
            .with("corre", s.get_visore_corre()).with("tempo", t(s.get_visore_tempo())).with("spazio", t(s.get_spazio())).with("messaggi", messaggi).into())
    }

    pub fn fai(ui: &Principale, tipo: &str, cosa: &str, n: &[f32]) {
        let f = ui.window();
        let s = ui.global::<Stato>();
        let tasto = |k: Key| { let text: slint::SharedString = k.into(); f.dispatch_event(WindowEvent::KeyPressed { text: text.clone() }); f.dispatch_event(WindowEvent::KeyReleased { text }); };
        let p = |x: f32, y: f32| slint::LogicalPosition::new(x, y);
        let button = PointerEventButton::Left;
        match (tipo, n) {
            ("trascina", &[x, y, a, b]) => {
                f.dispatch_event(WindowEvent::PointerMoved { position: p(x, y) });
                f.dispatch_event(WindowEvent::PointerPressed { position: p(x, y), button });
                for i in 1..=8 { let k = i as f32 / 8.0; f.dispatch_event(WindowEvent::PointerMoved { position: p(x + (a - x) * k, y + (b - y) * k) }) }
                f.dispatch_event(WindowEvent::PointerReleased { position: p(a, b), button });
            }
            ("sopra", &[x, y]) => f.dispatch_event(WindowEvent::PointerMoved { position: p(x, y) }),
            ("copia", _) => if let Some((che, p)) = cosa.split_once(',') { sistema::copia(p, che.parse().unwrap_or(1)) },
            ("cancella", _) => tasto(Key::Backspace),
            ("spazio", _) => tasto(Key::Space),
            ("davanti", _) => sistema::fingi_davanti(cosa == "si"),
            ("avviso", &[c, a]) => { crate::con(|f, ui| f.apri_da_fuori(ui, c as i64, a as i64)); }
            ("nascondi", _) => crate::chiudi_o_nascondi(),
            ("menu", _) => sistema::tasto(match cosa { "z" | "Z" => 6, "x" => 7, "c" => 8, "v" => 9, "q" => 12, "w" => 13, _ => 0 }, cosa, 1 | if cosa.chars().any(char::is_uppercase) { 2 } else { 0 }),
            ("vero", _) => if let Some((c, t)) = cosa.split_once(',') { sistema::tasto(c.parse().unwrap_or(0), t, 0) },
            ("voci", _) => { annota("voci", &sistema::voci()); }
            ("come", _) => { annota("come", &sistema::come()); }
            #[cfg(feature = "discord")]
            ("discord", _) => { annota("discord", &crate::discord::come()); }
            #[cfg(feature = "discord")]
            ("discord-muovi", _) => { let n: Vec<f64> = cosa.split(',').filter_map(|x| x.parse().ok()).collect(); if let [passi, x, y] = n[..] { annota("discord-muovi", &crate::discord::muovi(passi as i32, x, y)); } }
            // il pezzo scelto lo sa solo Slint: si copia, negli appunti finti
            ("stato", _) if s.get_scelto().is_empty() => { annota("stato", &stato(ui, "")); }
            ("stato", _) => {
                LEGGO.set(true);
                s.set_copia_scelto(s.get_copia_scelto() + 1);
                poi(ui, 40, |ui| { LEGGO.set(false); let t = appunti().unwrap_or_default(); annota("stato", &stato(ui, &t)); });
            }
            ("posto", _) => {
                s.set_dove(cosa.into());
                poi(ui, 40, |ui| { let s = ui.global::<Stato>(); annota("posto", &format!("{} {}", s.get_dove_y() as i32, s.get_dove_alto() as i32)); s.set_dove("".into()) });
            }
            ("dice", _) => {
                s.set_scorre_chiesto(s.get_scorre_chiesto() + 1);
                poi(ui, 40, |ui| { let s = ui.global::<Stato>(); annota("dice", &format!("{} messaggi={}", s.get_scorre(), s.get_messaggi().row_count())); });
            }
            ("video", _) => { annota("video", &format!("quadri={} tempo={} muto={}", filmato::QUADRI.load(Ordering::Relaxed) > 1, s.get_visore_tempo(), filmato::MUTO.load(Ordering::Relaxed))); }
            _ => eprintln!("gesto non capito: {tipo}:{cosa}"),
        }
    }
}
