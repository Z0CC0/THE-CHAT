//! I DATI SUL DISCO: `settings.json`, `events.jsonl`, `segreti.bin`, `segreti-whatsapp.bin`,
//! `telegram/` e `whatsapp/` (i loro database cifrati).
//! Il motore e' l'unico che scrive.
use std::io;
use std::path::{Path, PathBuf};

use crate::json::{self, Object, Value};
use crate::lingua::LINGUE;

pub const SCHEMA: i64 = 1;
pub const EVENTI_TENUTI: usize = 1000;
const TESTA: &str = "settings.json";

/// Gli interruttori, nell'ordine in cui si mostrano: (nome, di serie, solo dalla finestra, spiegazione).
pub const INTERRUTTORI: [(&str, bool, bool, &str); 9] = [
    ("avvisi", true, false, concat!("gli avvisi di ", sistema!(), " per i messaggi nuovi")),
    ("suono", true, false, "il suono degli avvisi"),
    ("resta_acceso", false, false, "il motore resta acceso quando la finestra si chiude"),
    ("scarica_foto", true, false, "le foto delle chat aperte si scaricano da sole; spento, al clic"),
    ("tieni_file", true, false, concat!("foto, video, gif, vocali e audio restano sul ", pc!(), "; spento, si eliminano lasciando la chat")),
    ("sticker", true, false, "gli sticker si vedono e si mandano; spento, la finestra usa meno memoria"),
    ("ai_telegram", true, true, "dal terminale si leggono le chat di Telegram"),
    ("ai_whatsapp", true, true, "dal terminale si leggono le chat di WhatsApp"),
    ("ai_invia", false, true, "dal terminale si inviano, cambiano ed eliminano messaggi"),
];

#[derive(Clone, Debug, PartialEq)]
pub struct Impostazioni { interruttori: [bool; INTERRUTTORI.len()], /// Quale di `MISURE`.
    pub testi: usize, /// Quale di `LINGUE`.
    pub lingua: usize }

/// Quanto sono grandi i testi e le emoji.
pub const MISURE: [&str; 3] = ["piccolo", "medio", "grande"];

impl Default for Impostazioni {
    fn default() -> Self { Impostazioni { interruttori: INTERRUTTORI.map(|i| i.1), testi: 1, lingua: 0 } }
}

impl Impostazioni {
    pub fn vale(&self, nome: &str) -> bool { INTERRUTTORI.iter().position(|i| i.0 == nome).is_some_and(|i| self.interruttori[i]) }
    pub fn metti(&mut self, nome: &str, valore: bool) {
        if let Some(i) = INTERRUTTORI.iter().position(|i| i.0 == nome) { self.interruttori[i] = valore }
    }
    pub fn oggetto(&self) -> Object { INTERRUTTORI.iter().zip(self.interruttori).fold(Object::new().with("lingua", LINGUE[self.lingua]).with("testi", MISURE[self.testi]), |o, (i, v)| o.with(i.0, v)) }
}

/// Dove stanno i dati di serie. Accanto ai lanciatori su Windows; sul Mac nella Libreria: dentro un'app firmata non si
/// scrive, e la Scrivania e Documenti possono finire su iCloud.
fn di_serie() -> PathBuf {
    #[cfg(target_os = "macos")]
    if let Some(casa) = std::env::home_dir() { return casa.join("Library/Application Support/THE CHAT") }
    // THE CHAT with Discord e' un'app a parte: i dati dell'altra non li tocca, nemmeno appena costruita
    #[cfg(all(windows, feature = "discord"))]
    if std::env::current_exe().is_ok_and(|e| e.ancestors().any(|p| p.file_name().is_some_and(|n| n == "target"))) { return programma().join("data-discord") }
    programma().join("data")
}

/// La cartella dei dati c'e', e sul Mac la legge solo l'utente. La prepara il motore, l'unico che scrive.
pub fn prepara(c: &Path) -> io::Result<()> {
    std::fs::create_dir_all(c)?;
    #[cfg(unix)]
    std::fs::set_permissions(c, std::os::unix::fs::PermissionsExt::from_mode(0o700))?;
    Ok(())
}

/// `--data`, poi `THECHAT_DATA`, poi quella di serie.
pub fn cartella(opzione: Option<&str>) -> PathBuf {
    let intera = |t: &str| { let p: PathBuf = Path::new(t).components().collect(); std::path::absolute(&p).unwrap_or(p) };
    if let Some(c) = opzione { return intera(c) }
    match std::env::var_os("THECHAT_DATA") { Some(v) if !v.is_empty() => intera(&v.to_string_lossy()), _ => di_serie() }
}

/// La cartella del programma: quella sopra `target/`.
pub fn programma() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let sopra = exe.ancestors().find(|p| p.file_name().is_some_and(|n| n == "target")).and_then(Path::parent);
    sopra.or(exe.parent()).unwrap_or(Path::new(".")).to_path_buf()
}

/// UTF-8 stretto, con o senza BOM.
pub fn in_testo(b: Vec<u8>) -> Option<String> {
    let t = String::from_utf8(b).ok()?;
    Some(match t.strip_prefix('\u{feff}') { Some(r) => r.into(), None => t })
}
pub fn leggi_testo(p: &Path) -> Option<String> { in_testo(std::fs::read(p).ok()?) }

pub fn scrivi(p: &Path, testo: &str) -> io::Result<()> {
    if let Some(c) = p.parent() { std::fs::create_dir_all(c)? }
    let mut t = p.as_os_str().to_os_string();
    t.push(".tmp");
    std::fs::write(&t, testo)?;
    std::fs::rename(&t, p)
}

/// La lingua se le impostazioni non la dicono: fino alla 0.1.3 c'era solo l'italiano, e chi usa gia' l'app la ritrova cosi'.
fn di_partenza(c: &Path) -> usize { [TESTA, "segreti.bin", "segreti-whatsapp.bin", "events.jsonl", "emoji.json"].iter().any(|f| c.join(f).exists()) as usize }

/// La lingua scelta si scrive al primo avvio: dopo, i dati di un'app nuova sembrerebbero quelli di una vecchia.
pub fn ferma_lingua(c: &Path) {
    let detta = leggi_testo(&c.join(TESTA)).and_then(|t| json::parse(&t).ok()).is_some_and(|o| o.as_object().is_some_and(|o| o.get("lingua").is_some()));
    if let (false, (i, false)) = (detta, leggi_impostazioni(c)) { let _ = scrivi_impostazioni(c, &i); }
}

/// Le impostazioni, e se il file e' di una versione piu' nuova (allora non si tocca).
pub fn leggi_impostazioni(c: &Path) -> (Impostazioni, bool) {
    let mut i = Impostazioni { lingua: di_partenza(c), ..Default::default() };
    let Some(Ok(Value::Object(o))) = leggi_testo(&c.join(TESTA)).map(|t| json::parse(&t)) else { return (i, false) };
    let nuovo = match o.get("schema") { None => false, Some(Value::Int(n)) => *n > SCHEMA, Some(Value::Float(f)) => *f > SCHEMA as f64, Some(_) => true };
    if nuovo { return (i, true) }
    for (nome, ..) in INTERRUTTORI { if let Some(Value::Bool(v)) = o.get(nome) { i.metti(nome, *v) } }
    if let Some(m) = o.get("testi").and_then(Value::as_str).and_then(|t| MISURE.iter().position(|m| *m == t)) { i.testi = m }
    if let Some(l) = o.get("lingua").and_then(Value::as_str).and_then(|t| LINGUE.iter().position(|l| *l == t)) { i.lingua = l }
    (i, false)
}

pub fn scrivi_impostazioni(c: &Path, i: &Impostazioni) -> io::Result<()> {
    let mut o = Object::new().with("schema", SCHEMA);
    for (k, v) in i.oggetto().iter() { o.set(k, v.clone()) }
    scrivi(&c.join(TESTA), &(json::indented(&o.into()) + "\n"))
}

#[derive(Clone, Debug, PartialEq)]
pub struct Evento { pub comando: String, pub ids: Vec<String>, pub testo: String }

fn righe(c: &Path) -> Vec<String> {
    leggi_testo(&c.join("events.jsonl")).unwrap_or_default().split('\n').map(|r| r.trim_matches([' ', '\t', '\r']).to_string()).filter(|r| !r.is_empty()).collect()
}
pub fn numero(e: &Object) -> i64 { match e.get("n") { Some(Value::Int(n)) => *n, _ => 0 } }
pub fn eventi(c: &Path) -> Vec<Object> {
    righe(c).iter().filter_map(|r| match json::parse(r) { Ok(Value::Object(e)) if matches!(e.get("n"), Some(Value::Int(_))) => Some(e), _ => None }).collect()
}
pub fn ultimo_evento(c: &Path) -> i64 { eventi(c).iter().map(numero).max().unwrap_or(0) }

pub fn scrivi_eventi(c: &Path, nuovi: &[Evento]) -> io::Result<()> {
    if nuovi.is_empty() { return Ok(()) }
    let (mut r, mut n) = (righe(c), ultimo_evento(c));
    let quando = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S+00:00").to_string();
    for e in nuovi {
        n = n.saturating_add(1);
        r.push(json::compact(&Object::new().with("n", n).with("when", &quando).with("command", &e.comando).with("ids", e.ids.clone()).with("text", &e.testo).into()));
    }
    scrivi(&c.join("events.jsonl"), &r[r.len().saturating_sub(EVENTI_TENUTI)..].iter().map(|x| format!("{x}\n")).collect::<String>())
}
