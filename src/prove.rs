//! PROVE, senza mostrare la finestra: `--gesti "<ms>:<gesto>:<cosa>;…"`, l'ultimo e' `esci:`.
//! clic:x,y  doppio:x,y  premi:x,y  muovi:x,y  molla:x,y  scelto:nota (scrive chi ha il testo scelto)  ctrl:c  destro:x,y  rotella:x,y,quanto  tasti:testo  invio:  a-capo:  esc:  freccia:destra  allega:file  misura:1280x760  foto:file.png  esci:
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
                ("esci", _) => crate::chiudi(),
                _ => eprintln!("gesto non capito: {tipo}:{cosa}"),
            }
        });
    }
}
