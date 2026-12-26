//! IL CANALE COL MOTORE: una richiesta HTTP a 127.0.0.1, JSON all'andata e al ritorno. Lo usano terminale e finestra.
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use crate::json::{self, Object, Value};

pub const PORTA: u16 = 8797;

pub enum Muto { Spento, Altro, Porta(String) }

/// `THECHAT_PORT`, o 8797.
pub fn porta() -> Result<u16, String> {
    match std::env::var("THECHAT_PORT") {
        Ok(v) if !v.is_empty() => v.bytes().all(|b| b.is_ascii_digit()).then(|| v.parse::<u16>().ok()).flatten().filter(|p| *p > 0).ok_or(v),
        _ => Ok(PORTA),
    }
}

pub fn chiedi(metodo: &str, via: &str, corpo: Option<Object>) -> Result<Object, Muto> {
    let porta = porta().map_err(Muto::Porta)?;
    let mut c = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], porta)), Duration::from_secs(1)).map_err(|_| Muto::Spento)?;
    let corpo = corpo.map(|o| json::compact(&o.into())).unwrap_or_default();
    let testa = format!("{metodo} {via} HTTP/1.1\r\nHost: 127.0.0.1:{porta}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", corpo.len());
    let mut raw = Vec::new();
    c.write_all(testa.as_bytes()).and_then(|()| c.write_all(corpo.as_bytes())).and_then(|()| c.read_to_end(&mut raw)).map_err(|_| Muto::Spento)?;
    let testo = String::from_utf8(raw).map_err(|_| Muto::Altro)?;
    match testo.split_once("\r\n\r\n").map(|(_, b)| json::parse(b)) { Some(Ok(Value::Object(o))) => Ok(o), _ => Err(Muto::Altro) }
}
