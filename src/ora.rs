//! LE ORE COME SI LEGGONO, nel fuso di questo PC: «18:20», «ieri», «24/12/2026».
use chrono::{DateTime, Local, TimeZone};

use crate::lingua::{italiano, tr};
use crate::trf;

fn locale(secondi: i64) -> DateTime<Local> { Local.timestamp_opt(secondi, 0).earliest().unwrap_or_else(Local::now) }

pub fn adesso() -> i64 { Local::now().timestamp() }

/// Solo l'ora: dentro una chat.
pub fn ora(secondi: i64) -> String { locale(secondi).format("%H:%M").to_string() }

/// Quanti giorni fa.
fn fa(secondi: i64, adesso: i64) -> i64 { (locale(adesso).date_naive() - locale(secondi).date_naive()).num_days() }
/// «24/12/2026»; in inglese «24 Dec 2026», perche' coi soli numeri giorno e mese si scambiano.
fn data(secondi: i64) -> String { locale(secondi).format(if italiano() { "%d/%m/%Y" } else { "%-d %b %Y" }).to_string() }

/// «Oggi», «Ieri» o la data: il titolo di un giorno di messaggi.
pub fn giorno(secondi: i64, adesso: i64) -> String { match fa(secondi, adesso) { 0 => tr("Oggi").into(), 1 => tr("Ieri").into(), _ => data(secondi) } }

/// Nell'elenco delle chat: l'ora di oggi, «ieri», la data.
pub fn in_elenco(secondi: i64, adesso: i64) -> String { match fa(secondi, adesso) { 0 => ora(secondi), 1 => tr("ieri").into(), _ => data(secondi) } }

/// Giorno e ora: «oggi 18:20», «24/12/2026 18:20».
pub fn completa(secondi: i64, adesso: i64) -> String { format!("{} {}", match fa(secondi, adesso) { 0 => tr("oggi").into(), 1 => tr("ieri").into(), _ => data(secondi) }, ora(secondi)) }

/// Dentro una frase: «alle 18:20», «ieri alle 18:20», «il 24/12/2026».
pub fn quando(secondi: i64, adesso: i64) -> String {
    match fa(secondi, adesso) { 0 => trf!("alle {}", ora(secondi)), 1 => trf!("ieri alle {}", ora(secondi)), _ => trf!("il {}", data(secondi)) }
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
