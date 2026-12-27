//! GLI INDIRIZZI WEB dentro un messaggio: dove cominciano e finiscono, e cosa apre il clic. Si apre sempre e solo cio' che si legge.
use std::ops::Range;

/// I nomi piu' comuni, per riconoscere un indirizzo scritto senza `https://` ne' `www.`
const DOMINI: [&str; 40] = ["it", "com", "org", "net", "eu", "io", "dev", "app", "gg", "tv", "me", "info", "biz", "edu", "gov", "co", "ai", "uk", "de", "fr", "es", "ch", "at", "be", "nl", "pt", "pl", "se", "us", "ca", "ru", "jp", "cn", "br", "xyz", "shop", "store", "online", "site", "link"];

fn comincia(t: &str, con: &str) -> bool { t.get(..con.len()).is_some_and(|x| x.eq_ignore_ascii_case(con)) }

/// `sito.it`, `www.sito.it:8080/pagina`: nomi separati da punti, l'ultimo fra quelli noti.
fn e_un_nome(t: &str, noto: bool) -> bool {
    let nome = t.split(['/', '?', '#']).next().unwrap_or("");
    let (nome, porta) = nome.split_once(':').unwrap_or((nome, "0"));
    let pezzi: Vec<&str> = nome.split('.').collect();
    let buoni = pezzi.len() > 1 && pezzi.iter().all(|p| !p.is_empty() && !p.starts_with('-') && !p.ends_with('-') && p.chars().all(|c| c.is_alphanumeric() || c == '-'));
    buoni && !porta.is_empty() && porta.bytes().all(|c| c.is_ascii_digit()) && (!noto || DOMINI.iter().any(|d| pezzi[pezzi.len() - 1].eq_ignore_ascii_case(d)))
}

/// Gli indirizzi, in ordine, in byte.
pub fn trova(testo: &str) -> Vec<Range<usize>> {
    let mut v = Vec::new();
    let mut da = 0;
    for parola in testo.split(|c: char| c.is_whitespace() || c.is_control() || "<>\"«»“”".contains(c)) {
        let inizio = parola.as_ptr() as usize - testo.as_ptr() as usize;
        if inizio < da { continue }
        // «(https://…» e «guarda:https://…»: da dove comincia l'indirizzo
        let minuscola = parola.to_ascii_lowercase();
        let salto = ["https://", "http://"].iter().filter_map(|h| minuscola.find(h)).min().unwrap_or_else(|| parola.len() - parola.trim_start_matches(['(', '[', '{', '\'', '*', '_', '~']).len());
        let mut t = &parola[salto..];
        // la punteggiatura in fondo e' della frase; una parentesi solo se non si e' aperta dentro
        while let Some(c) = t.chars().last() {
            let aperta = match c { ')' => Some('('), ']' => Some('['), '}' => Some('{'), _ => None };
            let via = match aperta { Some(a) => t.matches(c).count() > t.matches(a).count(), None => ".,;:!?'*_~…’".contains(c) };
            if !via { break }
            t = &t[..t.len() - c.len_utf8()];
        }
        let resto = ["https://", "http://"].iter().find(|h| comincia(t, h)).map(|h| &t[h.len()..]);
        let buono = match resto {
            // anche localhost e gli indirizzi a numeri; mai un nome utente davanti: maschera il sito vero
            Some(r) => { let nome = r.split(['/', '?', '#']).next().unwrap_or(""); !nome.is_empty() && !nome.contains('@') && !nome.contains('\\') }
            None => e_un_nome(t, !comincia(t, "www.")),
        };
        if buono { v.push(inizio + salto..inizio + salto + t.len()); da = inizio + salto + t.len() }
    }
    v
}

/// Cio' che si da' al browser.
pub fn indirizzo(t: &str) -> String { if comincia(t, "http://") || comincia(t, "https://") { t.into() } else { format!("https://{t}") } }

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn si_riconoscono_gli_indirizzi_e_non_il_resto() {
        let v = |t: &str| trova(t).into_iter().map(|r| t[r].to_string()).collect::<Vec<_>>();
        assert_eq!(v("guarda https://esempio.it/a?b=c#d, poi http://x.y/z."), ["https://esempio.it/a?b=c#d", "http://x.y/z"]);
        assert_eq!(v("(vedi www.esempio.it) e google.com!"), ["www.esempio.it", "google.com"]);
        assert_eq!(v("https://it.wikipedia.org/wiki/Roma_(città) così 😀 HTTPS://A.IT"), ["https://it.wikipedia.org/wiki/Roma_(città)", "HTTPS://A.IT"]);
        assert_eq!(v("ecco:https://a.it/x\nhttp://localhost:3000/ http://192.168.1.31"), ["https://a.it/x", "http://localhost:3000/", "http://192.168.1.31"]);
        assert!(v("ciao.come va? 3.5 foto.jpg io@posta.it javascript:alert(1) file:///c:/x https:// ... e.g. https://google.com@cattivo.it 12.30").is_empty());
        assert_eq!([indirizzo("google.com"), indirizzo("HTTP://a.it")], ["https://google.com", "HTTP://a.it"]);
    }
}
