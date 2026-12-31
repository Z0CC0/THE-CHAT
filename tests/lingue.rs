//! LE DUE LINGUE: nessun testo senza inglese, nessuna traduzione che non serve, e cosa cambia scegliendo. Sta in un programma di prova
//! suo: la lingua e' una per tutto il processo, e le altre prove parlano italiano.
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use the_chat::comandi::{NOT_COMMANDS, REGISTRY};
use the_chat::{dati, emoji, lingua, ora, trf};

fn radice() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// I sorgenti di una cartella, senza le prove in fondo ne' le righe di commento.
fn sorgenti(cartella: &str, coda: &str) -> Vec<(String, String)> {
    std::fs::read_dir(radice().join(cartella)).unwrap().map(|f| f.unwrap().path()).filter(|p| p.extension().is_some_and(|e| e == coda)).map(|p| {
        let t = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
        let t = t.split("\n#[cfg(test)]").next().unwrap().lines().map(|r| if r.trim_start().starts_with("//") { "" } else { r }).collect::<Vec<_>>().join("\n");
        (p.file_name().unwrap().to_string_lossy().into_owned(), t)
    }).collect()
}

/// I testi fra virgolette di un sorgente, con cio' che viene prima di ognuno.
fn fra_virgolette(t: &str) -> Vec<(&str, String)> {
    let (mut v, mut i) = (Vec::new(), 0);
    let b = t.as_bytes();
    while i < b.len() {
        if b[i] == b'\'' && (b.get(i + 2) == Some(&b'\'') || b.get(i + 1) == Some(&b'\\')) { i += if b[i + 1] == b'\\' { 4 } else { 3 }; continue }
        if b[i] == b'r' && t[i..].starts_with("r#\"") { i += 3 + t[i + 3..].find("\"#").unwrap() + 2; continue }
        if b[i] == b'/' && t[i..].starts_with("// ") { i += t[i..].find('\n').unwrap_or(t.len() - i); continue }
        // il testo grezzo di Go: SQL
        if b[i] == b'`' { i += 2 + t[i + 1..].find('`').unwrap_or(t.len() - i - 2); continue }
        if b[i] != b'"' { i += 1; continue }
        let (da, mut testo) = (i, String::new());
        i += 1;
        while i < b.len() && b[i] != b'"' {
            if b[i] == b'\\' { testo.push(if b[i + 1] == b'n' { '\n' } else { b[i + 1] as char }); i += 2; continue }
            let c = t[i..].chars().next().unwrap();
            testo.push(c);
            i += c.len_utf8();
        }
        i += 1;
        v.push((&t[..da], testo));
    }
    v
}

/// Un testo che una persona leggerebbe come italiano.
fn italiana(t: &str) -> bool {
    if t.chars().filter(|c| c.is_alphabetic()).count() < 2 { return false }
    let parole: BTreeSet<&str> = t.split(|c: char| !c.is_alphabetic()).collect();
    t.contains(['à', 'è', 'é', 'ì', 'ò', 'ù', '«']) || (t.contains(' ') && ["di", "il", "la", "le", "un", "una", "del", "della", "che", "non", "per", "con", "si", "è", "da", "questo", "questa", "sono", "solo", "nessun", "nessuna"].iter().any(|p| parole.contains(p)))
}

#[test]
fn ogni_testo_ha_il_suo_inglese_e_niente_di_troppo() {
    let d = lingua::dizionario();
    let mut scritti = BTreeSet::new();
    let mut mancano = Vec::new();
    for (nome, t) in sorgenti("ui", "slint") {
        for (prima, x) in fra_virgolette(&t) {
            if prima.ends_with("@tr(") { if !d.contains_key(&x) { mancano.push(format!("{nome}: {x}")) } }
            else if italiana(&x) { mancano.push(format!("{nome}: senza @tr: {x}")) }
            scritti.insert(x);
        }
    }
    for (nome, t) in sorgenti("src", "rs").into_iter().chain(sorgenti("strumenti/installa/src", "rs")).filter(|(n, _)| !["lingua.rs", "prove.rs"].contains(&n.as_str())) {
        for (prima, x) in fra_virgolette(&t) {
            let detto = ["tr(", "trf!(", "detto(&c, "].iter().any(|p| prima.strip_suffix(p).is_some_and(|q| !q.ends_with(|c: char| c.is_alphanumeric() || c == '_')));
            // i valori dei dati e i passi dell'accesso restano uguali in ogni lingua
            let dato = ["mancano api_id e api_hash", "spento", "in invio", "in uscita"].contains(&x.as_str()) || x.starts_with("serve ");
            // un errore interno e la spiegazione degli interruttori non si mostrano
            let interno = nome == "dati.rs" || prima.ends_with("panic!(") || prima.ends_with("expect(") || prima.ends_with("unreachable!(");
            if (detto || (italiana(&x) && !dato && !interno)) && !d.contains_key(&x.replace("{x}", "{}")) { mancano.push(format!("{nome}: {x}")) }
            scritti.insert(x.replace("{x}", "{}"));
        }
    }
    // il ponte parla italiano, e il motore lo traduce: un testo spezzato da un dato ha un buco li' dove sta il dato
    for (nome, t) in sorgenti("whatsapp", "go").into_iter().filter(|(n, _)| n != "finta.go") {
        for (_, x) in fra_virgolette(&t) {
            if !italiana(&x) || x.contains("=?") || x.contains(" from chat") || x.contains(" into chat") { continue }
            match d.keys().find(|k| **k == x || (k.contains("{}") && k.split("{}").any(|p| p == x))) { Some(k) => { scritti.insert(k.clone()); } None => mancano.push(format!("{nome}: {x}")) }
        }
        scritti.extend(fra_virgolette(&t).into_iter().map(|x| x.1));
    }
    let di_troppo: Vec<_> = d.keys().filter(|k| !scritti.contains(*k)).collect();
    assert!(mancano.is_empty() && di_troppo.is_empty(), "senza inglese:\n{}\n\nnon servono: {di_troppo:#?}", mancano.join("\n"));
}

#[test]
fn l_inglese_e_fatto_bene() {
    for (it, en) in lingua::dizionario() {
        assert!(!en.is_empty() && it.matches("{}").count() == en.matches("{}").count(), "i buchi di «{it}»");
        assert_eq!((it.starts_with(' '), it.ends_with(' '), it.matches('\n').count()), (en.starts_with(' '), en.ends_with(' '), en.matches('\n').count()), "gli spazi di «{it}»");
        assert!(!en.contains(['à', 'è', 'ì', 'ò', 'ù', '«', '»']), "{en}");
    }
}

/// Tutto cio' che cambia con la lingua, in una prova sola.
#[test]
fn si_parla_inglese_e_poi_italiano() {
    let descrizioni = || REGISTRY.iter().map(|c| the_chat::json::compact(&c.describe().into())).chain(NOT_COMMANDS.iter().map(|x| lingua::tr(x.0).into())).collect::<Vec<String>>().join("\n");
    assert!(!lingua::italiano(), "di serie e' inglese");
    assert_eq!((lingua::tr("Un momento…"), trf!("{} iscritti", 3).as_str()), ("One moment…", "3 subscribers"));
    assert_eq!(lingua::traduci("il numero +391 non è su WhatsApp"), "the number +391 is not on WhatsApp");
    assert_eq!(lingua::traduci("PEER_FLOOD"), "PEER_FLOOD");
    assert_eq!((ora::in_elenco(0, 86400 * 400).len() > 9, ora::giorno(86400, 86400).as_str()), (true, "Today"));
    assert!(emoji::cerca("pizza")[0].emoji[0].segno == "🍕" && !emoji::cerca("heart").is_empty() && emoji::cerca("cuore").is_empty());
    let inglese = descrizioni();
    assert!(!inglese.contains(['à', 'è', 'ì', 'ò', 'ù']), "{inglese}");
    assert!(lingua::scegli(1) && !lingua::scegli(1));
    assert_eq!((lingua::tr("Un momento…"), lingua::traduci("il numero +391 non è su WhatsApp").as_str(), ora::giorno(86400, 86400).as_str()), ("Un momento…", "il numero +391 non è su WhatsApp", "Oggi"));
    assert!(emoji::cerca("heart").is_empty() && !emoji::cerca("cuore").is_empty());
    assert!(descrizioni().contains("può") && descrizioni() != inglese);
}

/// Chi usava gia' l'app la ritrova in italiano, chi comincia adesso la trova in inglese, e la scelta resta.
#[test]
fn chi_c_era_gia_resta_in_italiano() {
    let c = std::env::temp_dir().join(format!("the-chat-lingue-{}", std::process::id()));
    let quale = |c: &Path| lingua::LINGUE[dati::leggi_impostazioni(c).0.lingua];
    let prova = |file: Option<(&str, &str)>, attesa: &str| {
        let _ = std::fs::remove_dir_all(&c);
        std::fs::create_dir_all(&c).unwrap();
        if let Some((f, t)) = file { std::fs::write(c.join(f), t).unwrap() }
        assert_eq!(quale(&c), attesa, "{file:?}");
        dati::ferma_lingua(&c);
        std::fs::write(c.join("segreti.bin"), "x").unwrap();   // dopo l'accesso i dati ci sono anche in un'app nuova
        assert_eq!(quale(&c), attesa, "dopo l'accesso: {file:?}");
    };
    prova(None, "en");
    prova(Some(("settings.json", r#"{"schema": 1, "suono": false}"#)), "it");
    assert!(!dati::leggi_impostazioni(&c).0.vale("suono"), "le altre scelte restano");
    prova(Some(("segreti-whatsapp.bin", "x")), "it");
    prova(Some(("settings.json", r#"{"schema": 1, "lingua": "en"}"#)), "en");
    prova(Some(("settings.json", r#"{"schema": 1, "lingua": "it"}"#)), "it");
    // di una versione piu' nuova: non si tocca
    std::fs::write(c.join("settings.json"), r#"{"schema": 9}"#).unwrap();
    dati::ferma_lingua(&c);
    assert_eq!(std::fs::read_to_string(c.join("settings.json")).unwrap(), r#"{"schema": 9}"#);
    std::fs::remove_dir_all(&c).unwrap();
}
