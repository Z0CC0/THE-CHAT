//! THE CHAT: cio' che finestra, motore e terminale hanno in comune.
/// Le parole che cambiano fra i due sistemi, dentro `concat!`.
#[cfg(windows)]
#[macro_export]
macro_rules! pc { () => { "PC" } }
#[cfg(not(windows))]
#[macro_export]
macro_rules! pc { () => { "Mac" } }
#[cfg(windows)]
#[macro_export]
macro_rules! sistema { () => { "Windows" } }
#[cfg(not(windows))]
#[macro_export]
macro_rules! sistema { () => { "macOS" } }

pub mod comandi;
pub mod dati;
pub mod avviso;
pub mod canale;
pub mod chiave;
pub mod cli;
pub mod json;
pub mod lingua;
pub mod motore;
pub mod ora;
pub mod risposte;
pub mod segreti;
pub mod td;
pub mod telegram;
pub mod vocale;
pub mod link;
pub mod emoji;
pub mod memoria;
