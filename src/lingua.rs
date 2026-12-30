//! LA LINGUA di finestra, motore e terminale: l'inglese di serie, o l'italiano per chi lo sceglie nelle impostazioni.
//! Nel codice un testo da leggere si scrive in italiano, e quella e' la sua chiave: l'inglese sta in un file solo,
//! `lingue/en/LC_MESSAGES/the-chat.po`. In `ui/*.slint` un testo e' `@tr("…")`; in Rust `tr("…")`, o `trf!("… {}", dato)`.
//! Il ponte di WhatsApp parla sempre italiano: cio' che dice si traduce quando arriva, con `traduci`.
//! I nomi dei comandi, dei parametri e i valori dei dati non cambiano con la lingua. Che non manchi niente lo prova `tests/lingue.rs`.
use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// Come si scrivono nelle impostazioni. La prima e' quella di serie.
pub const LINGUE: [&str; 2] = ["en", "it"];
// le prove dentro la libreria parlano italiano: girano insieme, e la lingua e' una
static ITALIANO: AtomicBool = AtomicBool::new(cfg!(test));

pub fn italiano() -> bool { ITALIANO.load(Ordering::Relaxed) }

/// La lingua da qui in avanti, un posto di `LINGUE`. Vero se prima era un'altra.
pub fn scegli(lingua: usize) -> bool { ITALIANO.swap(lingua == 1, Ordering::Relaxed) != (lingua == 1) }

/// Dall'italiano all'inglese, com'e' nel file.
pub fn dizionario() -> &'static HashMap<String, String> {
    static D: OnceLock<HashMap<String, String>> = OnceLock::new();
    D.get_or_init(|| {
        let (mut d, mut chiave) = (HashMap::new(), String::new());
        for r in include_str!("../lingue/en/LC_MESSAGES/the-chat.po").lines() {
            if let Some(x) = r.strip_prefix("msgid ") { chiave = letto(x) } else if let Some(x) = r.strip_prefix("msgstr ") { d.insert(std::mem::take(&mut chiave), letto(x)); }
        }
        d.remove("");
        d
    })
}

/// Un testo fra virgolette, con le sue barre.
fn letto(t: &str) -> String {
    let (mut fuori, mut c) = (String::new(), t.trim().trim_start_matches('"').strip_suffix('"').unwrap_or("").chars());
    while let Some(x) = c.next() {
        fuori.push(match x { '\\' => match c.next() { Some('n') => '\n', Some(y) => y, None => '\\' }, x => x });
    }
    fuori
}

/// Un testo nella lingua scelta. Cio' che non si conosce resta com'e'.
pub fn tr(testo: &str) -> &str {
    if italiano() { return testo }
    dizionario().get(testo).map_or(testo, String::as_str)
}

/// Un testo coi suoi dati, uno per ogni `{}`.
pub fn riempi(testo: &str, dati: &[&dyn Display]) -> String {
    let (mut fuori, mut dati) = (String::new(), dati.iter());
    for (i, p) in tr(testo).split("{}").enumerate() {
        if i > 0 { if let Some(d) = dati.next() { fuori += &d.to_string() } }
        fuori += p;
    }
    fuori
}

/// `format!` nella lingua scelta: solo `{}`, coi dati nell'ordine dell'italiano.
#[macro_export]
macro_rules! trf { ($testo:literal $(, $dato:expr)* $(,)?) => { $crate::lingua::riempi($testo, &[$(&$dato as &dyn std::fmt::Display),*]) }; }

/// Un testo gia' composto, che arriva dal ponte: si cerca intero, poi fra quelli con un dato dentro.
pub fn traduci(testo: &str) -> String {
    if italiano() { return testo.into() }
    if let Some(t) = dizionario().get(testo) { return t.clone() }
    dizionario().iter().filter_map(|(it, en)| {
        let (a, b) = it.split_once("{}").filter(|(a, b)| a.len() > 10 && !b.contains("{}"))?;
        let dato = testo.strip_prefix(a)?.strip_suffix(b)?;
        Some((a.len(), en.replace("{}", dato)))
    }).max().map_or_else(|| testo.into(), |x| x.1)
}
