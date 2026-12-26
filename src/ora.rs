//! LE ORE COME SI LEGGONO, nel fuso di questo PC: «18:20», «ieri», «24/12/2026».
use chrono::{DateTime, Local, TimeZone};

fn locale(secondi: i64) -> DateTime<Local> { Local.timestamp_opt(secondi, 0).earliest().unwrap_or_else(Local::now) }

pub fn adesso() -> i64 { Local::now().timestamp() }

/// Solo l'ora: dentro una chat.
pub fn ora(secondi: i64) -> String { locale(secondi).format("%H:%M").to_string() }

/// «Oggi», «Ieri» o la data: il titolo di un giorno di messaggi.
pub fn giorno(secondi: i64, adesso: i64) -> String {
    let (g, oggi) = (locale(secondi).date_naive(), locale(adesso).date_naive());
    match (oggi - g).num_days() { 0 => "Oggi".into(), 1 => "Ieri".into(), _ => g.format("%d/%m/%Y").to_string() }
}

/// Nell'elenco delle chat: l'ora di oggi, «ieri», la data.
pub fn in_elenco(secondi: i64, adesso: i64) -> String {
    match giorno(secondi, adesso).as_str() { "Oggi" => ora(secondi), "Ieri" => "ieri".into(), data => data.into() }
}

/// Dentro una frase: «alle 18:20», «ieri alle 18:20», «il 24/12/2026».
pub fn quando(secondi: i64, adesso: i64) -> String {
    match giorno(secondi, adesso).as_str() { "Oggi" => format!("alle {}", ora(secondi)), "Ieri" => format!("ieri alle {}", ora(secondi)), data => format!("il {data}") }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn oggi_ieri_e_prima() {
        let mezzogiorno = Local.with_ymd_and_hms(2026, 12, 26, 12, 0, 0).unwrap().timestamp();
        assert_eq!((in_elenco(mezzogiorno - 3600, mezzogiorno), quando(mezzogiorno - 3600, mezzogiorno)), ("11:00".into(), "alle 11:00".into()));
        assert_eq!((in_elenco(mezzogiorno - 86400, mezzogiorno), giorno(mezzogiorno - 86400, mezzogiorno)), ("ieri".into(), "Ieri".into()));
        assert_eq!(quando(mezzogiorno - 5 * 86400, mezzogiorno), "il 21/12/2026");
    }
}
