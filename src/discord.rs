//! DISCORD DENTRO LA FINESTRA: c'e' solo nell'edizione con Discord (`--features discord`). Il lavoro vero e' in `discord.m` sul Mac e in
//! `discord_win.rs` su Windows: qui si passa dove sta il riquadro, e si dice alla finestra come sta Discord. Ai suoi server non parla nessuno di noi.
#[cfg(target_os = "macos")]
use std::ffi::{c_char, c_int, c_void};

use slint::ComponentHandle;

use crate::{Principale, Stato};

#[cfg(windows)]
#[path = "discord_win.rs"]
mod win;

#[cfg(target_os = "macos")]
extern "C" {
    fn discord_parti(dice: extern "C" fn(c_int, f64, f64), vista: *mut c_void, finto: c_int);
    fn discord_posto(si: bool, x: f64, y: f64, largo: f64, alto: f64, angolo: f64);
    fn discord_lato(si: bool, x: f64, y: f64, largo: f64, alto: f64);
    fn discord_fai(cosa: c_int);
    fn discord_lascia();
    fn discord_riposa();
    fn discord_come() -> *mut c_char;
    fn discord_muovi(passi: c_int, dx: f64, dy: f64) -> *mut c_char;
}

pub fn collega(ui: &Principale) {
    let s = ui.global::<Stato>();
    s.set_con_discord(true);
    #[cfg(windows)]
    {
        s.on_discord_posto(|si, x, y, largo, alto, angolo| win::dove(si, x as f64, y as f64, largo as f64, alto as f64, angolo as f64));
        s.on_discord_lato(|si, x, y, largo, alto| win::lato(si, x as f64, y as f64, largo as f64, alto as f64));
        s.on_discord_fai(win::fai);
    }
    #[cfg(target_os = "macos")]
    {
        s.on_discord_posto(|si, x, y, largo, alto, angolo| unsafe { discord_posto(si, x as f64, y as f64, largo as f64, alto as f64, angolo as f64) });
        s.on_discord_lato(|si, x, y, largo, alto| unsafe { discord_lato(si, x as f64, y as f64, largo as f64, alto as f64) });
        s.on_discord_fai(|cosa| unsafe { discord_fai(cosa) });
    }
}

/// Appena la finestra di macOS c'e'. Una prova ha il suo finto Discord (`THECHAT_DISCORD_FINTO`, il numero del processo) e non tocca mai quello vero.
#[cfg(target_os = "macos")]
pub fn parti(ui: &Principale, vista: *mut c_void) {
    let finto = if crate::prove::in_prova() { std::env::var("THECHAT_DISCORD_FINTO").ok().and_then(|p| p.parse().ok()).unwrap_or(-1) } else { 0 };
    unsafe { discord_parti(dice, vista, finto) }
    ui.invoke_posa_discord();
}

/// Lo stesso su Windows: la finestra c'e' un attimo dopo `show`.
#[cfg(windows)]
pub fn appena_c_e(ui: &Principale) {
    let w = ui.as_weak();
    slint::Timer::single_shot(std::time::Duration::from_millis(5), move || {
        let Some(ui) = w.upgrade() else { return };
        let Some(f) = crate::sistema::finestra(&ui) else { return appena_c_e(&ui) };
        win::parti(racconta, f);
        ui.invoke_posa_discord();
    });
}

#[cfg(target_os = "macos")]
extern "C" fn dice(stato: c_int, largo: f64, alto: f64) { racconta(stato, largo, alto) }

fn racconta(stato: i32, largo: f64, alto: f64) {
    // arriva anche mentre Slint sta disponendo la finestra
    slint::Timer::single_shot(std::time::Duration::ZERO, move || { crate::con(|_, ui| {
        let s = ui.global::<Stato>();
        if stato == 5 { return s.set_vista("discord".into()); }   // richiamato dal Dock o con cmd-tab: si vede qui, non davanti a una chat
        if stato == 8 { return s.set_non_letti_discord(largo as i32); }
        #[cfg(windows)]
        if stato == win::ALTROVE { return s.set_discord_stato(5); }
        if stato >= 6 { return s.set_discord_vestito(stato == 6); }
        s.set_discord_stato(stato);
        s.set_discord_largo(largo as f32);
        s.set_discord_alto(alto as f32);
    }); });
}

#[cfg(windows)]
pub use win::{aspetta, come, lascia};
#[cfg(target_os = "macos")]
pub fn lascia() { unsafe { discord_lascia() } }
#[cfg(target_os = "macos")]
pub fn riposa() { unsafe { discord_riposa() } }
/// Per le prove.
#[cfg(target_os = "macos")]
pub fn come() -> String { crate::sistema::mio(unsafe { discord_come() }).unwrap_or_default() }
#[cfg(target_os = "macos")]
pub fn muovi(passi: i32, dx: f64, dy: f64) -> String { crate::sistema::mio(unsafe { discord_muovi(passi, dx, dy) }).unwrap_or_default() }
