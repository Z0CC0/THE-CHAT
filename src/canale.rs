//! IL CANALE COL MOTORE: una richiesta HTTP a 127.0.0.1, JSON all'andata e al ritorno. Lo usano terminale (`chiedi`) e finestra
//! (`dalla_finestra`), ognuno con la sua chiave. Prima di mandare qualcosa il motore deve dimostrare di essere lui (`chiave.rs`).
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::chiave::{self, Quale};
use crate::dati;
use crate::json::{self, Object, Value};

pub const PORTA: u16 = if cfg!(all(windows, feature = "discord")) { 8798 } else { 8797 };

/// `Estraneo`: c'e' un motore, ma non e' quello di questi dati; con la cartella su cui dice di lavorare.
pub enum Muto { Spento, Altro, Porta(String), Estraneo(String) }

fn detta(variabile: &str) -> bool { std::env::var_os(variabile).is_some_and(|v| !v.is_empty()) }

/// `THECHAT_PORT`, o 8797.
pub fn porta() -> Result<u16, String> {
    match std::env::var("THECHAT_PORT") {
        Ok(v) if !v.is_empty() => v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse::<u16>().ok()).flatten().filter(|p| *p > 0).ok_or(v),
        _ => Ok(PORTA),
    }
}

pub fn chiedi(metodo: &str, via: &str, corpo: Option<Object>) -> Result<Object, Muto> { sicura(Quale::Terminale, metodo, via, corpo) }
pub fn dalla_finestra(via: &str, corpo: Object) -> Result<Object, Muto> { sicura(Quale::Finestra, "POST", via, Some(corpo)) }

/// Se il motore cambia fra il saluto e la domanda la chiave non vale piu': rifiuta senza fare niente, e si ricomincia.
fn sicura(quale: Quale, metodo: &str, via: &str, corpo: Option<Object>) -> Result<Object, Muto> {
    let corpo = corpo.map(|o| json::compact(&o.into())).unwrap_or_default();
    for _ in 0..10 {
        let chiave = riconosci(quale)?;
        let (o, rifiutata) = manda(metodo, via, &corpo, Some((quale, &chiave)))?;
        if !rifiutata { return Ok(o) }
        std::thread::sleep(Duration::from_millis(50));
    }
    Err(Muto::Estraneo(String::new()))
}

/// La chiave, se chi risponde dimostra di averla. Finora non ha avuto niente di nostro: solo un testo a caso.
fn riconosci(quale: Quale) -> Result<String, Muto> {
    let ciao = chiave::nuova().map_err(|_| Muto::Altro)?;
    let (chi, _) = manda("GET", &format!("/who?hello={ciao}"), "", None)?;
    let dice = |k: &str| chi.get(k).and_then(Value::as_str).unwrap_or("");
    // un motore delle versioni di prima non sa rispondere, ma si presenta nell'errore
    if dice("program") != "thechat" && !dice("error").starts_with("thechat engine:") { return Err(Muto::Altro) }
    let sua = dice("data");
    // chi nomina solo la porta vuole il motore che c'e' li': la chiave si cerca dove dice lui, e vale solo se e' di questo utente
    let solo_porta = quale == Quale::Terminale && detta("THECHAT_PORT") && !detta("THECHAT_DATA") && di_questo_disco(Path::new(sua));
    let dove = if solo_porta { PathBuf::from(sua) } else { dati::cartella(None) };
    // si legge adesso, dopo la risposta: un motore appena acceso scrive la chiave prima di rispondere
    chiave::leggi(&dove, quale).filter(|k| chiave::uguale(dice(quale.prova()), &chiave::prova(k, &ciao))).ok_or_else(|| Muto::Estraneo(sua.into()))
}

/// Intera, e non di rete: aprire `\\altro\cartella` farebbe presentare Windows a quel computer.
fn di_questo_disco(p: &Path) -> bool {
    #[cfg(windows)]
    { matches!(p.components().next(), Some(std::path::Component::Prefix(x)) if matches!(x.kind(), std::path::Prefix::Disk(_))) && p.is_absolute() }
    #[cfg(not(windows))]
    { p.is_absolute() }
}

/// La risposta, e se e' un rifiuto (403). Senza chiave parla con uno sconosciuto: poca pazienza, e poco da leggere.
fn manda(metodo: &str, via: &str, corpo: &str, chiave: Option<(Quale, &str)>) -> Result<(Object, bool), Muto> {
    let porta = porta().map_err(Muto::Porta)?;
    let mut c = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], porta)), Duration::from_secs(1)).map_err(|_| Muto::Spento)?;
    if chiave.is_none() { let _ = c.set_read_timeout(Some(Duration::from_secs(5))); }
    let chi = chiave.map(|(q, k)| format!("{}: {k}\r\n", q.testata())).unwrap_or_default();
    let testa = format!("{metodo} {via} HTTP/1.1\r\nHost: 127.0.0.1:{porta}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{chi}Connection: close\r\n\r\n", corpo.len());
    let mut raw = Vec::new();
    let letto = c.write_all(testa.as_bytes()).and_then(|()| c.write_all(corpo.as_bytes())).and_then(|()| c.take(if chiave.is_none() { 64 << 10 } else { u64::MAX }).read_to_end(&mut raw));
    letto.map_err(|e| if matches!(e.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) { Muto::Altro } else { Muto::Spento })?;
    let testo = String::from_utf8(raw).map_err(|_| Muto::Altro)?;
    match testo.split_once("\r\n\r\n").map(|(_, b)| json::parse(b)) { Some(Ok(Value::Object(o))) => Ok((o, testo.starts_with("HTTP/1.1 403"))), _ => Err(Muto::Altro) }
}
