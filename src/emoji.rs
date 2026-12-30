//! LE EMOJI da scegliere: l'elenco (`lingue/emoji-*.txt`, li fa `strumenti/emoji.py`), divise in gruppi, e la ricerca per nome.
use crate::lingua::{italiano, tr};

/// Il segno e i suoi nomi: uno per lingua, con le stesse emoji nello stesso ordine.
fn elenco() -> &'static str { if italiano() { include_str!("../lingue/emoji-it.txt") } else { include_str!("../lingue/emoji-en.txt") } }
/// Quante stanno su una riga del pannello.
pub const PER_RIGA: usize = 9;
/// Quante se ne ricordano fra le usate.
pub const USATE: usize = 2 * PER_RIGA;

pub struct Emoji { pub segno: &'static str, pub nome: &'static str, parole: &'static str }
/// Una riga del pannello: un titolo, oppure delle emoji.
#[derive(Default)]
pub struct Riga { pub titolo: &'static str, pub emoji: Vec<Emoji> }

fn una(r: &'static str) -> Option<Emoji> {
    let mut p = r.split('\t');
    Some(Emoji { segno: p.next()?, nome: p.next()?, parole: p.next()? })
}

/// Minuscole e senza accenti: «perché» si trova scrivendo «perche».
fn liscia(t: &str) -> String {
    t.chars().flat_map(char::to_lowercase).map(|c| match c { 'à' | 'á' | 'â' => 'a', 'è' | 'é' | 'ê' => 'e', 'ì' | 'í' | 'î' => 'i', 'ò' | 'ó' | 'ô' => 'o', 'ù' | 'ú' | 'û' => 'u', '’' => '\'', c => c }).collect()
}

fn a_righe(v: Vec<Emoji>, righe: &mut Vec<Riga>) {
    let mut v = v.into_iter().peekable();
    while v.peek().is_some() { righe.push(Riga { titolo: "", emoji: v.by_ref().take(PER_RIGA).collect() }) }
}

/// Tutte: prima le usate di recente, poi i gruppi.
pub fn tutte(usate: &[String]) -> Vec<Riga> {
    let mut righe = Vec::new();
    let recenti: Vec<Emoji> = usate.iter().filter_map(|u| elenco().lines().filter_map(una).find(|e| e.segno == u)).collect();
    if !recenti.is_empty() { righe.push(Riga { titolo: tr("Usate di recente"), emoji: Vec::new() }); a_righe(recenti, &mut righe) }
    let mut gruppo = Vec::new();
    for r in elenco().lines() {
        match r.strip_prefix("# ") {
            Some(titolo) => { a_righe(std::mem::take(&mut gruppo), &mut righe); righe.push(Riga { titolo, emoji: Vec::new() }) }
            None => gruppo.extend(una(r)),
        }
    }
    a_righe(gruppo, &mut righe);
    righe
}

/// Quelle in cui ogni parola cercata comincia una parola: prima chi l'ha nel nome.
pub fn cerca(testo: &str) -> Vec<Riga> {
    let cercate: Vec<String> = liscia(testo).split_whitespace().map(str::to_string).collect();
    let dentro = |t: &str| { let t = liscia(t); cercate.iter().all(|c| t.split(|x: char| !x.is_alphanumeric()).any(|p| p.starts_with(c.as_str()))) };
    let mut v: Vec<(u8, Emoji)> = elenco().lines().filter_map(una).filter_map(|e| {
        let posto = if liscia(e.nome) == cercate.join(" ") { 0 } else if dentro(e.nome) { 1 } else if dentro(&format!("{} {}", e.nome, e.parole)) { 2 } else { return None };
        Some((posto, e))
    }).collect();
    v.sort_by_key(|x| x.0);
    let mut righe = Vec::new();
    a_righe(v.into_iter().map(|x| x.1).collect(), &mut righe);
    righe
}

/// Vero se e' una di quelle dell'elenco.
pub fn esiste(segno: &str) -> bool { elenco().lines().filter_map(una).any(|e| e.segno == segno) }

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn l_elenco_e_la_ricerca() {
        let t = tutte(&["🍕".into(), "non esiste".into()]);
        assert_eq!((t[0].titolo, t[1].emoji.len(), t[1].emoji[0].nome, t[2].titolo), ("Usate di recente", 1, "pizza", "Faccine"));
        assert_eq!(t.iter().filter(|r| !r.titolo.is_empty()).count(), 10);
        assert!(t.iter().all(|r| r.emoji.len() <= PER_RIGA && (r.titolo.is_empty() != r.emoji.is_empty())) && elenco().lines().filter(|r| !r.starts_with("# ")).all(|r| una(r).is_some_and(|e| !e.nome.is_empty())));
        let c = |x: &str| cerca(x).into_iter().flat_map(|r| r.emoji).map(|e| e.segno).collect::<Vec<_>>();
        assert_eq!(c("PIZZA")[0], "🍕");
        assert!(c("cuore ross").contains(&"❤️") && c("citta").contains(&"🏙️") && c("xyzzy").is_empty());
        assert!(esiste("❤️") && !esiste("x"));
    }
}
