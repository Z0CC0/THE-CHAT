//! PROVE, senza mostrare la finestra: `--gesti "<ms>:<gesto>:<cosa>;…"`, l'ultimo e' `esci:`.
//! clic:x,y  doppio:x,y  premi:x,y  muovi:x,y  molla:x,y  scelto:nota (scrive chi ha il testo scelto)  dove:nota (che pezzo di storia c'e' e quali reazioni)  guarda: (come se la finestra fosse in primo piano)  suona:nota (l'audio e la registrazione)  ctrl:c  destro:x,y  rotella:x,y,quanto  tasti:testo  invio:  a-capo:  esc:  freccia:destra  allega:file  misura:1280x760  foto:file.png  esci:
use std::time::Duration;

use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::ComponentHandle;

use crate::Principale;

/// La finestra di una prova non e' mai in primo piano: cio' che si muove si muove lo stesso.
pub fn in_prova() -> bool { std::env::args().any(|a| a == "--gesti") }

/// Salva in un PNG cio' che la finestra sta disegnando.
fn foto(ui: &Principale, file: &str) -> Result<(), Box<dyn std::error::Error>> {
    let i = ui.window().take_snapshot()?;
    let mut p = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(file)?), i.width(), i.height());
    p.set_color(png::ColorType::Rgba);
    p.set_depth(png::BitDepth::Eight);
    p.write_header()?.write_image_data(i.as_bytes())?;
    Ok(())
}

/// La persona finta sta guardando la finestra: cio' che c'e' davanti si segna letto.
pub static GUARDA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn gesti(ui: &Principale, gesti: &str) {
    ui.window().set_size(slint::PhysicalSize::new(1280, 760));
    for g in gesti.split(';').filter(|g| !g.trim().is_empty()) {
        let mut p = g.trim().splitn(3, ':');
        let (Some(ms), Some(tipo), cosa) = (p.next().and_then(|q| q.parse().ok()), p.next().map(str::to_owned), p.next().unwrap_or("").to_owned()) else { eprintln!("gesto non capito: {g}"); continue };
        let w = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(ms), move || {
            let ui = w.unwrap();
            let f = ui.window();
            let numeri: Vec<f32> = cosa.split([',', 'x']).filter_map(|x| x.parse().ok()).collect();
            let tasto = |text: slint::SharedString| { f.dispatch_event(WindowEvent::KeyPressed { text: text.clone() }); f.dispatch_event(WindowEvent::KeyReleased { text }); };
            match (tipo.as_str(), &numeri[..]) {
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
                ("guarda", _) => GUARDA.store(true, std::sync::atomic::Ordering::Relaxed),
                ("suona", _) => { let s = ui.global::<crate::Stato>(); println!("{cosa}: suona={:?} corre={} punto={:.2} tempo={:?} veloce={} registra={} detto={:?} avviso={:?}", s.get_suona().as_str(), s.get_suona_corre(), s.get_suona_punto(), s.get_suona_tempo().as_str(), s.get_suona_veloce(), s.get_registra(), s.get_registra_tempo().as_str(), s.get_avviso().as_str()) }
                ("scelto", _) => { let s = ui.global::<crate::Stato>(); println!("{cosa}: scelto={:?} bozza={:?}", s.get_scelto().as_str(), s.get_bozza().as_str()) }
                ("ctrl", _) => {
                    let m: slint::SharedString = Key::Control.into();
                    f.dispatch_event(WindowEvent::KeyPressed { text: m.clone() });
                    tasto(cosa.as_str().into());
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
                ("allega", _) => { crate::con(|f, ui| f.metti_sopra(ui, crate::Sopra::File(cosa.clone()))); }
                ("esc", _) => tasto(Key::Escape.into()),
                ("freccia", _) => tasto(if cosa == "destra" { Key::RightArrow } else { Key::LeftArrow }.into()),
                ("a-capo", _) => {
                    let m: slint::SharedString = Key::Shift.into();
                    f.dispatch_event(WindowEvent::KeyPressed { text: m.clone() });
                    tasto(Key::Return.into());
                    f.dispatch_event(WindowEvent::KeyReleased { text: m });
                }
                ("misura", [x, y]) => f.set_size(slint::PhysicalSize::new(*x as u32, *y as u32)),
                ("foto", _) => if let Err(e) = foto(&ui, &cosa) { eprintln!("foto: {e}") },
                // su un altro desktop di Windows, per misurare quanto pesa disegnare: vedi prove/peso.py
                ("mostra", _) => { let _ = ui.show(); }
                ("esci", _) => crate::chiudi(),
                _ => eprintln!("gesto non capito: {tipo}:{cosa}"),
            }
        });
    }
}
