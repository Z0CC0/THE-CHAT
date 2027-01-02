//! IL MOTORE: il processo che tiene collegati Telegram e WhatsApp, e il registro dei comandi. Ascolta solo su 127.0.0.1.
//!
//!   POST /commands   un comando o uno script `run`     POST /inspect   un pezzo dello stato
//!   GET  /status     il riassunto                      GET  /who       chi e', e la prova che lo e' davvero
//!
//! Solo `/who` risponde a tutti; il resto vuole una chiave (`src/chiave.rs`). Quella del terminale apre le vie qui sopra; le altre
//! sono della finestra, e vogliono la sua: POST /accesso (le credenziali, che non sono comandi), POST /vista,
//! POST /letti, POST /scarica, POST /revisione, POST /attendi,
//! POST /spegni. Anche `finestra: true`, che dice che c'e' la persona davanti, vuole la chiave della finestra: con l'altra valgono gli interruttori.
//! Difendono dagli altri utenti del computer e da chi sa solo bussare alla porta, non da un programma che legge i file dell'utente.
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use crate::canale;
use crate::chiave::{self, Quale};
use crate::comandi::{self as C, CommandError, Context};
use crate::dati;
use crate::emoji;
use crate::json::{self, Object, Value};
use crate::lingua::{self, tr, traduci};
use crate::ora;
use crate::risposte as A;
use crate::segreti;
use crate::td::{chiedi, tipo, Td};
use crate::vocale;
use crate::trf;
use crate::telegram::{servizio_di, Accesso, Messaggio, Modello, NOMI, TELEGRAM, WHATSAPP};

const VIE: &str = "GET /who, POST /commands, POST /inspect, GET /status";
/// Solo con la chiave della finestra.
const DELLA_FINESTRA: [&str; 10] = ["/accesso", "/vista", "/letti", "/ascoltato", "/emoji", "/scarica", "/file", "/revisione", "/attendi", "/spegni"];
const MASSIMO: usize = 16 << 20;

/// Cio' che conta delle intestazioni di una richiesta.
#[derive(Default)]
struct Testate { host: String, contenuto: String, finestra: String, terminale: String }

/// Una richiesta che il motore non legge: stato HTTP e perche'.
struct Rifiuto(u16, String);

pub struct Motore {
    cartella: PathBuf,
    /// Di questa accensione.
    chiave_finestra: String,
    chiave_terminale: String,
    /// Una richiesta alla volta.
    turno: Mutex<()>,
    modello: Arc<Mutex<Modello>>,
    /// I collegamenti accesi: WhatsApp, Telegram.
    td: [Mutex<Option<Arc<Td>>>; 2],
    /// La persona ha chiesto il codice QR: senza, il ponte di WhatsApp non resta acceso ad aspettare.
    vuole_qr: AtomicBool,
    /// Ci si sta spegnendo: un collegamento chiuso non si riapre.
    spegne: AtomicBool,
    /// Suona quando il modello cambia, o c'e' una chat da aprire: la finestra aspetta questa, non chiede di continuo.
    campana: Arc<Condvar>,
    da_aprire: Mutex<Option<(i64, i64)>>,
    /// Le chat di cui si stanno richiedendo gli argomenti.
    in_corso: Mutex<HashSet<i64>>,
    /// La chat (e l'argomento) che la finestra mostra, e se la persona la sta guardando.
    guardata: Mutex<((i64, i64), bool)>,
    /// Fino a quando si puo' dire che la finestra c'e': se cade, gli avvisi devono tornare.
    viva: Mutex<Option<Instant>>,
    /// I file gia' chiesti ai servizi per disegnare la finestra.
    chiesti: Mutex<HashSet<i64>>,
    /// Sul Mac: gli avvisi che la finestra deve ancora mostrare. Su Windows li mostra il motore, e resta vuota.
    avvisi: Mutex<Vec<Object>>,
    /// Le chat di cui si stanno chiedendo i messaggi fissati.
    fissati_in_corso: Mutex<HashSet<(i64, i64)>>,
}

/// Un guasto in una richiesta non deve bloccare le altre.
fn prendi<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|e| e.into_inner()) }

fn testo<'a>(o: &'a Object, k: &str) -> &'a str { o.get(k).and_then(Value::as_str).unwrap_or("") }
fn vero(o: &Object, k: &str) -> bool { matches!(o.get(k), Some(Value::Bool(true))) }
fn errore(x: &CommandError) -> Object {
    Object::new().with("ok", false).with("error", &x.message).with("line", x.line).with("param", x.param.clone())
}

/// TDLib, o quella finta delle prove (`THECHAT_TDJSON`). Nell'app del Mac sta in `Contents/Frameworks`.
fn libreria() -> PathBuf {
    const NOME: &str = if cfg!(windows) { "tdjson.dll" } else { "libtdjson.dylib" };
    std::env::var_os("THECHAT_TDJSON").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| {
        let nell_app = dati::programma().join("../Frameworks").join(NOME);
        if cfg!(target_os = "macos") && nell_app.exists() { nell_app } else { dati::programma().join("tdlib").join(NOME) }
    })
}

/// Il ponte di WhatsApp, o quello finto delle prove (`THECHAT_WHATSAPP`).
fn ponte() -> PathBuf {
    const NOME: &str = if cfg!(windows) { "thechat-whatsapp.exe" } else { "thechat-whatsapp" };
    std::env::var_os("THECHAT_WHATSAPP").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| {
        let accanto = std::env::current_exe().unwrap_or_default().with_file_name(NOME);
        if accanto.exists() { accanto } else { dati::programma().join("whatsapp").join(NOME) }
    })
}

/// La chiave di un archivio.
fn chiave_nuova() -> Result<String, String> { chiave::byte_a_caso::<32>().map(|b| C::in_base64(&b)) }

/// Come si presenta questo computer nell'elenco dei dispositivi di Telegram: modello e sistema.
fn questo_computer() -> (&'static str, String) {
    #[cfg(target_os = "macos")]
    {
        let p = std::fs::read_to_string("/System/Library/CoreServices/SystemVersion.plist").unwrap_or_default();
        let v = p.split_once("<key>ProductVersion</key>").and_then(|(_, r)| r.split_once("<string>")?.1.split_once("</string>")).map_or("", |x| x.0.trim());
        ("Mac", format!("macOS {v}").trim_end().to_string())
    }
    #[cfg(not(target_os = "macos"))]
    ("PC", "Windows 11".into())
}

impl Motore {
    fn nuovo(cartella: PathBuf, chiave_finestra: String, chiave_terminale: String) -> Arc<Motore> {
        Arc::new(Motore { cartella, chiave_finestra, chiave_terminale, turno: Mutex::new(()), modello: Arc::default(), td: Default::default(), vuole_qr: AtomicBool::new(false), spegne: AtomicBool::new(false), campana: Arc::default(), da_aprire: Mutex::new(None), viva: Mutex::new(None), in_corso: Mutex::default(), guardata: Mutex::default(), chiesti: Mutex::default(), avvisi: Mutex::default(), fissati_in_corso: Mutex::default() })
    }

    /// Il lucchetto del modello si prende e si lascia: chi sta per mettersi ad aspettare non deve perdere il suono.
    fn suona(&self) { drop(prendi(&self.modello)); self.campana.notify_all() }

    fn segreti(&self) -> PathBuf { self.cartella.join("segreti.bin") }
    /// La chiave dell'archivio di WhatsApp: c'e' solo se la persona ha chiesto di collegarlo.
    fn segreti_whatsapp(&self) -> PathBuf { self.cartella.join("segreti-whatsapp.bin") }

    /// Il collegamento di cui e' una chat o un file.
    fn di(&self, id: i64) -> Option<Arc<Td>> { prendi(&self.td[servizio_di(id)]).clone() }

    /// Cosa fare di ogni novita' di un servizio: subito nel modello; il resto lo fa un altro filo, che puo' anche aspettare.
    fn ascoltatore(&self, quale: usize) -> (impl Fn(Object) + Send + 'static, mpsc::Receiver<Object>) {
        let (manda, lavori) = mpsc::channel::<Object>();
        let (modello, campana) = (self.modello.clone(), self.campana.clone());
        (move |o: Object| {
            let (avviso, cambiato) = { let mut m = prendi(&modello); let prima = m.revisione; let a = m.applica(quale, &o); (a, m.revisione != prima) };
            if cambiato { campana.notify_all() }
            if avviso.is_some() || ["updateAuthorizationState", "ponteFinito", "updateMessageSendSucceeded"].contains(&tipo(&o)) { let _ = manda.send(o); }
        }, lavori)
    }

    /// Accende il ponte di WhatsApp, se la persona l'ha collegato. Falso se no.
    pub fn accendi_whatsapp(self: &Arc<Self>) -> Result<bool, String> {
        let mut td = prendi(&self.td[WHATSAPP]);
        if td.is_some() { return Ok(true) }
        if self.spegne.load(Ordering::Relaxed) || !self.segreti_whatsapp().exists() { return Ok(false) }
        let (ascolta, lavori) = self.ascoltatore(WHATSAPP);
        let nato = Arc::new(Td::accendi_ponte(&ponte(), ascolta)?);
        *td = Some(nato.clone());
        let io = self.clone();
        std::thread::spawn(move || for o in lavori { io.novita_whatsapp(&nato, &o) });
        Ok(true)
    }

    fn novita_whatsapp(self: &Arc<Self>, td: &Arc<Td>, o: &Object) {
        if tipo(o) == "updateMessageSendSucceeded" { return self.partito(o) }
        if o.get("message").is_some() { return self.avvisa_di(o) }
        let stato = o.get("authorization_state").and_then(Value::as_object);
        match stato.map_or(tipo(o), tipo) {
            "authorizationStateWaitTdlibParameters" => {
                let c = self.cartella.join("whatsapp");
                let guasto = match segreti::leggi(&self.segreti_whatsapp()) {
                    Ok(Some(s)) => td.domanda(chiedi("setTdlibParameters").with("database_directory", c.display().to_string()).with("files_directory", c.join("file").display().to_string()).with("parole", Motore::parole())
                        .with("database_encryption_key", s.get("chiave").cloned().unwrap_or(Value::Null)), Duration::from_secs(60)).err().map(|e| e.testo),
                    Ok(None) => return,
                    Err(e) => Some(e.to_string()),
                };
                if let Some(x) = guasto {
                    let mut m = prendi(&self.modello);
                    m.servizi[WHATSAPP].accesso = Accesso::Altro(format!("l'archivio di WhatsApp non si apre: {x}"));
                    m.revisione += 1;
                }
                self.campana.notify_all();
            }
            // non e' ancora collegato e nessuno sta guardando il codice: il processo non serve
            "authorizationStateWaitOtherDeviceConfirmation" => if !self.vuole_qr.load(Ordering::Relaxed) { td.lascia() },
            "authorizationStateReady" => {
                self.vuole_qr.store(false, Ordering::Relaxed);
                if !dati::leggi_impostazioni(&self.cartella).0.vale("tieni_file") { self.pulisci(prendi(&self.guardata).0.0) }
            }
            // uscita, da qui o dal telefono: il ponte ha gia' cancellato i suoi dati, la chiave non apre piu' niente
            "authorizationStateLoggingOut" => { let _ = std::fs::remove_file(self.segreti_whatsapp()); }
            "authorizationStateClosed" => { prendi(&self.chiesti).clear(); td.lascia() }
            "ponteFinito" => {
                let collegato = {
                    let mut m = prendi(&self.modello);
                    let c = !matches!(m.servizi[WHATSAPP].accesso, Accesso::Chiuso | Accesso::Qr);
                    if !matches!(m.servizi[WHATSAPP].accesso, Accesso::Chiuso) { m.applica(WHATSAPP, &chiedi("updateAuthorizationState").with("authorization_state", chiedi("authorizationStateClosed"))); }
                    if c { m.servizi[WHATSAPP].accesso = Accesso::Altro("il collegamento a WhatsApp si è interrotto: riparte fra poco".into()) }
                    c
                };
                *prendi(&self.td[WHATSAPP]) = None;
                self.campana.notify_all();
                if collegato {   // e' caduto da solo: si riaccende, senza fretta
                    std::thread::sleep(Duration::from_secs(10));
                    let _ = self.accendi_whatsapp();
                }
            }
            _ => {}
        }
    }

    /// Il messaggio di una novita' che merita un avviso.
    fn avvisa_di(self: &Arc<Self>, o: &Object) {
        if let Some(m) = o.get("message").and_then(Value::as_object) { let m = prendi(&self.modello).messaggio(m); self.avvisa(m) }
    }

    /// Un vocale registrato qui e' partito: la copia sul PC non serve piu', per riascoltarlo si riscarica.
    fn partito(&self, o: &Object) {
        let Some(m) = o.get("message").and_then(Value::as_object) else { return };
        let file = prendi(&self.modello).messaggio(m).file.and_then(|f| f.percorso).map(PathBuf::from);
        // un'immagine incollata resta: e' la foto che si vede nella chat
        if let Some(nome) = file.as_deref().filter(|f| f.extension().is_some_and(|e| e == "ogg")).and_then(Path::file_name) { let _ = std::fs::remove_file(vocale::cartella(&self.cartella).join(nome)); }
    }

    /// I vocali rimasti qui da piu' di una settimana, annullati male o mai partiti, e le immagini incollate.
    fn vocali_vecchi(&self) {
        for f in std::fs::read_dir(vocale::cartella(&self.cartella)).into_iter().flatten().flatten() {
            if f.metadata().and_then(|m| m.modified()).ok().and_then(|q| q.elapsed().ok()).is_some_and(|q| q > Duration::from_secs(7 * 86400)) { let _ = std::fs::remove_file(f.path()); }
        }
    }

    /// La persona vuole collegare WhatsApp: la chiave, il ponte, poi il codice da inquadrare.
    fn chiedi_qr(self: &Arc<Self>) -> Result<(), String> {
        self.vuole_qr.store(true, Ordering::Relaxed);
        if !self.segreti_whatsapp().exists() {
            // resti di un collegamento gia' tolto: con una chiave nuova non si aprirebbero
            let _ = std::fs::remove_dir_all(self.cartella.join("whatsapp"));
            segreti::scrivi(&self.segreti_whatsapp(), &Object::new().with("chiave", chiave_nuova()?)).map_err(|e| e.to_string())?;
        }
        for _ in 0..100 {
            self.accendi_whatsapp()?;   // di nuovo a ogni giro: quello di prima puo' stare ancora finendo
            match prendi(&self.modello).servizi[WHATSAPP].accesso.clone() {
                Accesso::Qr => break,
                Accesso::Pronto => return Ok(()),
                Accesso::Altro(x) => return Err(traduci(&x)),
                _ => {}
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let td = prendi(&self.td[WHATSAPP]).clone().ok_or(tr("il collegamento a WhatsApp non è partito: riprova"))?;
        td.domanda(chiedi("requestQrCodeAuthentication"), Duration::from_secs(30)).map(|_| ()).map_err(|e| format!("WhatsApp: {}", e.testo))
    }

    /// Accende Telegram, se ci sono le credenziali. Falso se mancano.
    pub fn accendi_telegram(self: &Arc<Self>) -> Result<bool, String> {
        let mut td = prendi(&self.td[TELEGRAM]);
        if td.is_some() { return Ok(true) }
        if segreti::leggi(&self.segreti()).map_err(|e| e.to_string())?.is_none() { return Ok(false) }
        let (ascolta, lavori) = self.ascoltatore(TELEGRAM);
        let nato = Arc::new(Td::accendi(&libreria(), ascolta)?);
        *td = Some(nato.clone());
        let io = self.clone();
        std::thread::spawn(move || for o in lavori { io.novita_telegram(&nato, &o) });
        Ok(true)
    }

    /// Cio' che il motore fa da solo quando Telegram cambia stato o arriva un messaggio.
    fn novita_telegram(self: &Arc<Self>, td: &Arc<Td>, o: &Object) {
        if tipo(o) == "updateMessageSendSucceeded" { return self.partito(o) }
        if o.get("message").is_some() { return self.avvisa_di(o) }
        match o.get("authorization_state").and_then(Value::as_object).map(tipo).unwrap_or("") {
            "authorizationStateWaitTdlibParameters" => if let Ok(Some(s)) = segreti::leggi(&self.segreti()) { let _ = self.parametri(td, &s); },
            "authorizationStateReady" => {
                // cio' che una chiusura brusca ha lasciato sul PC
                if !dati::leggi_impostazioni(&self.cartella).0.vale("tieni_file") { self.pulisci(prendi(&self.guardata).0.0) }
                // l'elenco arriva a pezzi, con le novita'; 404 vuol dire che e' finito
                for elenco in ["chatListMain", "chatListArchive"] {
                    while td.domanda(chiedi("loadChats").with("chat_list", chiedi(elenco)).with("limit", 100i64), Duration::from_secs(30)).is_ok() {}
                }
            }
            "authorizationStateClosed" => { prendi(&self.chiesti).clear(); if !self.spegne.load(Ordering::Relaxed) { td.rinasci() } }
            _ => {}
        }
    }

    /// L'avviso, se e' acceso e la persona non ha gia' davanti quella chat. Il clic apre la finestra li'.
    fn avvisa(self: &Arc<Self>, m: Messaggio) {
        let (i, _) = dati::leggi_impostazioni(&self.cartella);
        let (chat, attiva) = *prendi(&self.guardata);
        let davanti = attiva && prendi(&self.viva).is_some_and(|f| f > Instant::now());
        if !i.vale("avvisi") || ((chat == (m.chat, 0) || chat == (m.chat, m.argomento)) && davanti) { return }
        let (titolo, forum) = { let x = prendi(&self.modello); x.chat.get(&m.chat).map(|c| (c.titolo.clone(), x.e_forum(c))).unwrap_or_default() };
        let _ = forum && self.argomenti(m.chat).is_ok();   // la prima volta li chiede: serve il nome
        let titolo = match prendi(&self.modello).argomento_di(m.chat, m.argomento) { Some(a) => format!("{titolo} · {}", a.nome), None => titolo };
        let testo = if m.autore.is_empty() || m.autore == titolo { m.in_breve() } else { format!("{}: {}", m.autore, m.in_breve()) };
        #[cfg(windows)]
        {
            let io = self.clone();
            crate::avviso::mostra(&titolo, &testo, i.vale("suono"), move || {
                *prendi(&io.da_aprire) = Some((m.chat, if forum { m.argomento } else { 0 }));
                io.suona();
                let qui = std::env::current_exe().unwrap_or_default();
                // nel pacchetto ha il nome dell'app, appena compilata «the-chat.exe»
                let finestra = Some(qui.with_file_name(if cfg!(feature = "discord") { "THE CHAT with Discord.exe" } else { "THE CHAT.exe" })).filter(|p| p.exists()).unwrap_or_else(|| qui.with_file_name("the-chat.exe"));
                let _ = std::process::Command::new(finestra).spawn();   // se e' gia' aperta viene solo davanti
            });
        }
        // lo mostra la finestra; se non c'e' piu', un avviso vecchio non deve comparire la prossima volta che si apre
        #[cfg(not(windows))]
        if !crate::avviso::nel_file(&titolo, &testo, i.vale("suono")) && prendi(&self.viva).is_some_and(|f| f > Instant::now()) {
            prendi(&self.avvisi).push(Object::new().with("titolo", titolo).with("testo", testo).with("suono", i.vale("suono")).with("chat", m.chat).with("argomento", if forum { m.argomento } else { 0 }));
            self.suona();
        }
    }

    /// Dei gruppi divisi che dicono di avere non letti si vuole il conto vero, che sta negli argomenti. Non aspetta.
    fn conta_argomenti(self: &Arc<Self>, m: &Modello) {
        for c in m.tutte().into_iter().filter(|c| m.vecchi.contains(&c.id) && (c.non_letti > 0 || m.non_letti(c) > 0) && m.argomenti.contains_key(&c.id)) { let _ = self.argomenti(c.id); }
        for c in m.tutte().into_iter().filter(|c| c.non_letti > 0 && m.e_forum(c) && !m.argomenti.contains_key(&c.id)) {
            if !prendi(&self.in_corso).insert(c.id) { continue }
            let (io, id) = (self.clone(), c.id);
            std::thread::spawn(move || {
                let _ = io.argomenti(id);
                io.campana.notify_all();
                std::thread::sleep(Duration::from_secs(3));   // se Telegram non risponde non si insiste
                prendi(&io.in_corso).remove(&id);
            });
        }
    }

    /// Chiede i messaggi fissati della chat aperta, se non si sanno. Non aspetta: arrivati, la finestra rilegge.
    fn chiedi_fissati(self: &Arc<Self>, chat: i64, argomento: i64) {
        let Some(td) = self.di(chat) else { return };
        let copia = prendi(&self.modello).clone();
        if copia.fissati.contains_key(&(chat, argomento)) || !prendi(&self.fissati_in_corso).insert((chat, argomento)) { return }
        let io = self.clone();
        std::thread::spawn(move || {
            let v = C::fissati(&td, &copia, chat, argomento).unwrap_or_default();
            prendi(&io.fissati_in_corso).remove(&(chat, argomento));
            // chiusa la chat o cambiato qualcosa intanto: se serve si richiede
            { let mut m = prendi(&io.modello); if m.fissati_giro == copia.fissati_giro { m.fissati.insert((chat, argomento), v); } m.revisione += 1 }
            io.campana.notify_all();
        });
    }

    /// Fa in modo che il modello abbia gli argomenti di un gruppo. La prima volta aspetta Telegram; poi, se sono vecchi,
    /// li richiede un altro filo: al massimo ogni 3 secondi, perche' ogni volta e' una domanda al server.
    fn argomenti(self: &Arc<Self>, chat: i64) -> Result<(), String> {
        let Some(td) = self.di(chat) else { return Ok(()) };
        let copia = prendi(&self.modello).clone();
        if !copia.argomenti.contains_key(&chat) {
            let v = C::argomenti(&td, &copia, chat).map_err(|e| e.testo)?;
            prendi(&self.modello).metti_argomenti(chat, v);
        } else if copia.vecchi.contains(&chat) && prendi(&self.in_corso).insert(chat) {
            let io = self.clone();
            std::thread::spawn(move || {
                // cio' che cambia da qui in poi li fa di nuovo vecchi
                prendi(&io.modello).vecchi.remove(&chat);
                match C::argomenti(&td, &copia, chat) {
                    Ok(v) => { let mut m = prendi(&io.modello); let di_nuovo = m.vecchi.contains(&chat); m.metti_argomenti(chat, v); if di_nuovo { m.vecchi.insert(chat); } }
                    Err(_) => { prendi(&io.modello).vecchi.insert(chat); }
                }
                io.campana.notify_all();
                std::thread::sleep(Duration::from_secs(3));
                prendi(&io.in_corso).remove(&chat);
                { let mut m = prendi(&io.modello); if m.vecchi.contains(&chat) { m.revisione += 1 } }   // la finestra rilegge, e se li mostra ancora li richiede
                io.campana.notify_all();
            });
        }
        Ok(())
    }

    /// Chiede ai servizi i file che servono a disegnare, una volta sola: arrivano con le novita'.
    fn scarica_per_vedere(&self, file: impl Iterator<Item = i64>) {
        let mut chiesti = prendi(&self.chiesti);
        for f in file {
            if let (true, Some(td)) = (chiesti.insert(f), self.di(f)) { td.manda(chiedi("downloadFile").with("file_id", f).with("priority", 1i64).with("offset", 0i64).with("limit", 0i64).with("synchronous", false)) }
        }
    }

    /// Toglie dal PC foto, video, gif e vocali gia' visti, tranne quelli di una chat. Lo fa un altro filo.
    fn pulisci(self: &Arc<Self>, tranne: i64) {
        let accesi: Vec<Arc<Td>> = self.td.iter().filter_map(|t| prendi(t).clone()).collect();
        let io = self.clone();
        std::thread::spawn(move || {
            for td in accesi { let _ = td.domanda(C::svuota(true, tranne), Duration::from_secs(120)); }
            io.svuotato();
        });
    }

    /// I file non ci sono piu': se servono ancora si richiedono.
    fn svuotato(&self) {
        prendi(&self.chiesti).clear();
        prendi(&self.modello).revisione += 1;
        self.campana.notify_all();
    }

    fn parametri(&self, td: &Td, s: &Object) -> Result<(), String> {
        let c = self.cartella.join("telegram");
        let (modello, sistema) = questo_computer();
        let preso = |k: &str| s.get(k).cloned().unwrap_or(Value::Null);
        let r = chiedi("setTdlibParameters").with("use_test_dc", false).with("database_directory", c.display().to_string()).with("files_directory", c.join("file").display().to_string())
            .with("database_encryption_key", preso("chiave")).with("use_file_database", true).with("use_chat_info_database", true).with("use_message_database", true).with("use_secret_chats", false)
            .with("api_id", preso("api_id")).with("api_hash", preso("api_hash")).with("system_language_code", if lingua::italiano() { "it" } else { "en" }).with("device_model", modello).with("system_version", sistema).with("application_version", A::VERSION);
        td.domanda(r, Duration::from_secs(20)).map(|_| ()).map_err(|e| e.testo)
    }

    /// I nomi che il ponte di WhatsApp mette dove WhatsApp non ne da'.
    fn parole() -> Object { ["Gruppo", "numero nascosto", "Invito al gruppo"].into_iter().fold(Object::new(), |o, p| o.with(p, tr(p))) }

    /// Cambiata la lingua: si richiede cio' che il modello tiene gia' scritto, gli avvisi di servizio in fondo alle chat.
    fn altra_lingua(self: &Arc<Self>) {
        if let Some(td) = prendi(&self.td[WHATSAPP]).as_ref() { td.manda(chiedi("setOption").with("name", "parole").with("value", Motore::parole())) }
        let da_rifare: Vec<(i64, i64)> = {
            let mut m = prendi(&self.modello);
            m.fissati_giro += 1;
            m.fissati.clear();
            let divise: Vec<i64> = m.argomenti.keys().copied().collect();
            m.vecchi.extend(divise);
            m.chat.values().filter_map(|c| c.ultimo.as_ref()).filter(|u| u.tipo == "servizio").map(|u| (u.chat, u.id)).collect()
        };
        let io = self.clone();
        std::thread::spawn(move || {
            for (chat, id) in da_rifare {
                let Some(o) = io.di(chat).and_then(|td| td.domanda(chiedi("getMessage").with("chat_id", chat).with("message_id", id), Duration::from_secs(10)).ok()) else { continue };
                let mut m = prendi(&io.modello);
                let nuovo = m.messaggio(&o);
                // se intanto ne e' arrivato un altro, quello e' gia' nella lingua giusta
                if let Some(u) = m.chat.get_mut(&chat).and_then(|c| c.ultimo.as_mut()).filter(|u| u.id == id) { *u = nuovo; m.revisione += 1 }
            }
            io.suona();
        });
    }

    fn contesto(&self, corpo: &Object) -> (Context, Vec<String>) {
        let (impostazioni, bloccate) = dati::leggi_impostazioni(&self.cartella);
        lingua::scegli(impostazioni.lingua);
        let ctx = Context {
            modello: prendi(&self.modello).clone(), impostazioni, impostazioni_bloccate: bloccate, td: [WHATSAPP, TELEGRAM].map(|q| prendi(&self.td[q]).clone()), finestra: vero(corpo, "finestra"),
            cwd: PathBuf::from(testo(corpo, "cwd")), last: corpo.get("last").and_then(Value::as_str).map(str::to_string), adesso: ora::adesso(),
            azioni: Vec::new(), eventi: Vec::new(), da_aprire: None,
        };
        (ctx, if bloccate { vec!["settings.json".into()] } else { Vec::new() })
    }

    fn comandi(self: &Arc<Self>, corpo: &Object) -> Result<Object, Rifiuto> {
        let script = corpo.get("script").and_then(Value::as_str);
        let id = corpo.get("id").and_then(Value::as_str);
        if script.is_some() == id.is_some() { return Err(Rifiuto(400, "give \"id\" (one command) or \"script\" (the text of a run script), one of the two".into())) }
        let _turno = prendi(&self.turno);
        let (mut ctx, saltati) = self.contesto(corpo);
        let prima = ctx.impostazioni.clone();
        let prima_richiesti = ctx.modello.richiesti.clone();
        let limite = corpo.get("limit").and_then(Value::as_integer).map_or(A::LIMIT, |n| n.max(0) as usize);
        let vuoto = Object::new();
        let esito = match (script, id) {
            (Some(t), _) => A::script(&mut ctx, t).map(|(r, w)| (r, w, None)),
            (_, Some(id)) => {
                let digitati: Vec<String> = corpo.get("typed").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(|x| x.as_str().map(str::to_string)).collect();
                let p = corpo.get("params").and_then(Value::as_object).unwrap_or(&vuoto);
                A::uno(&mut ctx, id, p, &digitati, corpo.get("fields").and_then(Value::as_str), limite).map(|(r, t)| (vec![(id.to_string(), r)], C::find(id).is_some_and(|c| !c.read), t))
            }
            _ => unreachable!("controllato sopra"),
        };
        let esito = esito.and_then(|x| {
            if x.1 && !vero(corpo, "dry_run") {
                C::commit(&mut ctx, &self.cartella, &prima)?;
                if ctx.da_aprire.is_some() { *prendi(&self.da_aprire) = ctx.da_aprire }
                { let mut m = prendi(&self.modello); m.cercate.extend(&ctx.modello.cercate); let nuovi: Vec<i64> = ctx.modello.richiesti.difference(&prima_richiesti).copied().collect(); m.richiesti.extend(nuovi); }
                if x.0.iter().any(|r| r.0 == "file.svuota") { prendi(&self.chiesti).clear() }
                if prima.vale("tieni_file") && !ctx.impostazioni.vale("tieni_file") { self.pulisci(prendi(&self.guardata).0.0) }
                // si confronta con le impostazioni di prima: una `/vista` arrivata in mezzo puo' aver gia' cambiato la lingua
                if prima.lingua != ctx.impostazioni.lingua { lingua::scegli(ctx.impostazioni.lingua); self.altra_lingua() }
                prendi(&self.modello).revisione += 1;
                self.campana.notify_all();
            }
            Ok(x)
        });
        Ok(match esito {
            Err(x) => errore(&x),
            Ok((r, _, t)) => Object::new().with("ok", true).with("results", r.iter().map(|(id, o)| A::answer(id, o)).collect::<Vec<_>>()).with("cut", t).with("last", ctx.last),
        }.with("skipped", saltati))
    }

    fn inspect(&self, corpo: &Object) -> Object {
        let _turno = prendi(&self.turno);
        let (ctx, saltati) = self.contesto(corpo);
        let limite = corpo.get("limit").and_then(Value::as_integer).map_or(A::LIMIT, |n| n.max(0) as usize);
        match A::inspect(&ctx, testo(corpo, "path"), corpo.get("fields").and_then(Value::as_str), limite) {
            Err(x) => errore(&x),
            Ok((v, t)) => Object::new().with("ok", true).with("value", v).with("cut", t),
        }.with("skipped", saltati)
    }

    fn stato(&self) -> Object {
        let _turno = prendi(&self.turno);
        let (ctx, saltati) = self.contesto(&Object::new());
        A::stato(&ctx, &saltati, "idle", dati::ultimo_evento(&self.cartella))
    }

    // ---- le vie della finestra ------------------------------------------------------------

    /// Un passo dell'accesso. Le credenziali vanno a Telegram e basta: ne' eventi ne' errori le ripetono.
    fn accesso(self: &Arc<Self>, corpo: &Object) -> Object {
        let v = testo(corpo, "valore").trim();
        let whatsapp = testo(corpo, "servizio") == "whatsapp";
        let passo = || -> Result<(), String> {
            if testo(corpo, "passo") == "qr" { return self.chiedi_qr() }
            if whatsapp {
                if testo(corpo, "passo") != "esci" { return Err(tr("passo sconosciuto").into()) }
                let td = prendi(&self.td[WHATSAPP]).clone().ok_or(tr("WhatsApp non è collegato"))?;
                return td.domanda(chiedi("logOut"), Duration::from_secs(30)).map(|_| ()).map_err(|e| format!("WhatsApp: {}", e.testo));
            }
            if testo(corpo, "passo") == "api" {
                let (id, hash) = segreti::controlla_api(testo(corpo, "api_id"), testo(corpo, "api_hash"))?;
                let vecchi = segreti::leggi(&self.segreti()).ok().flatten();
                // la chiave del database resta la stessa: con un'altra il database di prima non si aprirebbe
                let chiave = match vecchi.as_ref().and_then(|s| s.get("chiave")).and_then(Value::as_str) { Some(k) => k.to_string(), None => chiave_nuova()? };
                let s = Object::new().with("api_id", id).with("api_hash", hash).with("chiave", chiave);
                segreti::scrivi(&self.segreti(), &s).map_err(|e| e.to_string())?;
                let gia = prendi(&self.td[TELEGRAM]).clone();
                return match gia {
                    None => self.accendi_telegram().map(|_| ()),
                    // credenziali cambiate prima di entrare: il cliente si chiude e rinasce con quelle nuove
                    Some(td) => { td.manda(chiedi("close")); Ok(()) }
                };
            }
            let td = prendi(&self.td[TELEGRAM]).clone().ok_or(tr("prima servono api_id e api_hash"))?;
            let r = match testo(corpo, "passo") {
                "telefono" => chiedi("setAuthenticationPhoneNumber").with("phone_number", v),
                "codice" => chiedi("checkAuthenticationCode").with("code", v),
                "password" => chiedi("checkAuthenticationPassword").with("password", testo(corpo, "valore")),
                "esci" => chiedi("logOut"),
                _ => return Err(tr("passo sconosciuto").into()),
            };
            td.domanda(r, Duration::from_secs(30)).map(|_| ()).map_err(|e| match e.testo.as_str() {
                "PHONE_NUMBER_INVALID" => tr("il numero non è valido: scrivilo col prefisso, per esempio +39…").into(),
                "PHONE_CODE_INVALID" => tr("il codice non è giusto").into(),
                "PHONE_CODE_EXPIRED" => tr("il codice è scaduto: ricomincia dal numero").into(),
                "PASSWORD_HASH_INVALID" => tr("la password non è giusta").into(),
                "API_ID_INVALID" | "API_ID_PUBLISHED_FLOOD" => tr("Telegram non accetta api_id e api_hash: ricontrollali su my.telegram.org").into(),
                altro => format!("Telegram: {altro}"),
            })
        };
        match passo() { Ok(()) => Object::new().with("ok", true), Err(x) => Object::new().with("ok", false).with("error", x) }
    }

    /// Tutto cio' che la finestra disegna: elenco, chat aperta coi messaggi, stato dell'accesso, impostazioni.
    fn vista(self: &Arc<Self>, corpo: &Object) -> Object {
        let numero = |k: &str| corpo.get(k).and_then(Value::as_integer).unwrap_or(0);
        let (gruppo, quale) = (numero("gruppo"), numero("argomento"));
        let mut guasto_gruppo = None;
        if gruppo != 0 { guasto_gruppo = self.argomenti(gruppo).err() }
        if quale != 0 && numero("chat") != gruppo { let _ = self.argomenti(numero("chat")); }
        let (ctx, _) = self.contesto(&corpo.clone().with("finestra", true));
        let m = &ctx.modello;
        self.conta_argomenti(m);
        let elenco: Vec<Object> = ctx.chat().into_iter().map(|c| C::forma_chat(&ctx, c).with("chat", c.id).with("foto", c.foto.as_ref().and_then(|f| f.percorso.clone())).with("forum", m.e_forum(c)).with("si_lascia", m.si_lascia(c)).with("gruppo", c.genere != crate::telegram::Genere::Privata && c.genere != crate::telegram::Genere::Segreta)).collect();
        let argomenti = m.chat.get(&gruppo).map(|c| Object::new().with("gruppo", gruppo).with("nome", &c.titolo).with("errore", guasto_gruppo)
            .with("lista", m.argomenti.get(&gruppo).map(|v| v.iter().filter(|a| !a.nascosto).map(|a| C::forma_argomento(&ctx, c, a)).collect::<Vec<_>>())));
        self.scarica_per_vedere(ctx.chat().iter().filter_map(|c| c.foto.as_ref()).filter(|f| f.percorso.is_none()).map(|f| f.id));
        let aperta = corpo.get("chat").and_then(Value::as_integer).and_then(|id| m.chat.get(&id)).map(|c| (c, m.argomento_di(c.id, quale))).filter(|(_, a)| quale == 0 || a.is_some()).map(|(c, a)| {
            let quanti = corpo.get("quanti").and_then(Value::as_integer).unwrap_or(50).clamp(1, 1000) as usize;
            let perno = numero("perno");
            let C::Pezzo { messaggi, cima, fondo, guasto } = match &ctx.td[servizio_di(c.id)] { Some(td) => C::attorno(td, m, c.id, quale, quanti, perno), None => C::Pezzo { cima: true, fondo: true, ..Default::default() } };
            let guasto = guasto.map(|e| e.testo);
            let mut messaggi = messaggi;
            // spenti: restano una parola, e non si scarica ne' si disegna niente
            if !ctx.impostazioni.vale("sticker") { for m in messaggi.iter_mut().filter(|m| m.tipo == "sticker") { m.file = None } }
            if ctx.impostazioni.vale("scarica_foto") { self.scarica_per_vedere(messaggi.iter().filter_map(|m| {
                let f = m.file.as_ref()?;
                if m.tipo == "sticker" { return None }
                if m.tipo == "foto" { return f.percorso.is_none().then_some(f.id) }
                f.miniatura.as_ref().filter(|x| x.1.is_none()).map(|x| x.0)
            })) }
            // pesano poco: gli sticker si vedono sempre
            self.scarica_per_vedere(messaggi.iter().filter(|m| m.tipo == "sticker").filter_map(|m| m.file.as_ref()).filter(|f| f.percorso.is_none()).map(|f| f.id));
            self.chiedi_fissati(c.id, quale);
            let fissati: Vec<Object> = m.fissati.get(&(c.id, quale)).into_iter().flatten().map(|x| Object::new().with("id", x.id).with("testo", x.in_breve())).collect();
            let o = C::forma_chat(&ctx, c).with("fissati", fissati);
            let o = match a { Some(a) => o.with("nome", &a.nome).with("bozza", &a.bozza).with("non_letti", a.non_letti), None => o };
            o.with("chat", c.id).with("unisciti", m.da_unirsi(c)).with("sondaggi", m.sondaggi(c)).with("in_anonimo", m.in_anonimo(c)).with("argomento", quale).with("foto", c.foto.as_ref().and_then(|f| f.percorso.clone())).with("sotto", if a.is_some() { trf!("in {}", c.titolo) } else { m.sotto(c, ctx.adesso) }).with("errore", guasto).with("perno", perno).with("cima", cima).with("fondo", fondo).with("messaggi", messaggi.iter().map(|x| {
                let gruppo = c.genere == crate::telegram::Genere::Gruppo && !x.mio;
                C::forma_messaggio(x, ctx.adesso).with("mio", x.mio).with("solo_ora", ora::ora(x.data)).with("giorno", ora::giorno(x.data, ctx.adesso)).with("nome", if gruppo { x.autore.as_str() } else { "" })
                    .with("modificato", x.modificato).with("file_id", x.file.as_ref().map(|f| f.id)).with("percorso", x.file.as_ref().and_then(|f| f.percorso.clone()))
                    .with("miniatura", x.file.as_ref().and_then(|f| f.miniatura.as_ref()?.1.clone())).with("byte", x.file.as_ref().map(|f| f.byte)).with("percento", x.file.as_ref().and_then(|f| f.percento))
                    .with("secondi", x.file.as_ref().map(|f| f.secondi)).with("largo", x.file.as_ref().map(|f| f.largo)).with("alto", x.file.as_ref().map(|f| f.alto))
                    .with("guasto", x.file.as_ref().map(|f| traduci(&f.guasto)).filter(|g| !g.is_empty())).with("guasto_giro", x.file.as_ref().map(|f| f.guasto_giro))
                    .with("voto", x.sondaggio.as_ref().map(|s| C::forma_sondaggio(s)))
                    .with("mini", x.file.as_ref().map(|f| f.mini.as_str()).filter(|m| !m.is_empty()))
            }).collect::<Vec<_>>())
        });
        let servizi: Vec<Object> = [WHATSAPP, TELEGRAM].into_iter().map(|q| {
            let s = &m.servizi[q];
            // spento: di Telegram mancano le credenziali; WhatsApp non e' mai stato collegato
            let nome = if q == TELEGRAM && s.accesso == Accesso::Spento && ctx.td[q].is_none() { Accesso::Parametri.nome() } else if q == WHATSAPP && matches!(s.accesso, Accesso::Spento | Accesso::Chiuso) && ctx.td[q].is_none() { Accesso::Qr.nome() } else { s.accesso.nome() };
            Object::new().with("nome", NOMI[q]).with("accesso", nome).with("pronto", s.accesso == Accesso::Pronto).with("rete", s.collegato).with("suggerimento", if q == WHATSAPP { traduci(&s.suggerimento) } else { s.suggerimento.clone() }).with("codice", &s.codice)
        }).collect();
        Object::new().with("revisione", m.revisione as i64).with("servizi", servizi).with("chat", elenco).with("argomenti", argomenti).with("aperta", aperta).with("manca", (numero("chat") != 0 && !m.chat.contains_key(&numero("chat"))).then(|| numero("chat"))).with("settings", ctx.impostazioni.oggetto())
    }

    /// La finestra dice quale chat mostra, e se la persona la sta guardando: quando cambia, non di continuo.
    fn revisione(self: &Arc<Self>, corpo: &Object) -> Object {
        let numero = |k: &str| corpo.get(k).and_then(Value::as_integer).unwrap_or(0);
        let chat = numero("chat");
        let prima = std::mem::replace(&mut *prendi(&self.guardata), ((chat, numero("argomento")), vero(corpo, "attiva"))).0.0;
        self.e_viva(Duration::ZERO);
        prendi(&self.modello).guardata = chat;
        if prima != chat {
            { let mut m = prendi(&self.modello); m.fissati_giro += 1; m.fissati.clear(); }
            for (id, cosa) in [(prima, "closeChat"), (chat, "openChat")] { if let (true, Some(td)) = (id != 0, self.di(id)) { td.manda(chiedi(cosa).with("chat_id", id)) } }
            if prima != 0 && !dati::leggi_impostazioni(&self.cartella).0.vale("tieni_file") { self.pulisci(chat) }
        }
        self.online();
        // la chat da aprire la da' solo /attendi: qui la finestra non la guarda, e andrebbe persa
        Object::new().with("ok", true)
    }

    /// WhatsApp ci vede online solo mentre la persona guarda una sua chat: da online il telefono smette di avvisare.
    /// Va ripetuto: dopo un minuto di silenzio il ponte ci toglie da solo.
    fn online(&self) {
        let ((chat, _), attiva) = *prendi(&self.guardata);
        let td = prendi(&self.td[WHATSAPP]).clone();
        if let Some(td) = td { td.manda(chiedi("setOption").with("name", "online").with("value", chiedi("optionValueBoolean").with("value", attiva && chat != 0 && servizio_di(chat) == WHATSAPP))) }
    }

    fn e_viva(&self, ancora: Duration) {
        let mut v = prendi(&self.viva);
        *v = (*v).max(Some(Instant::now() + ancora + Duration::from_secs(3)));
    }

    /// Un motore nato dalla finestra non resta acceso se lei sparisce senza dirlo. Da viva si fa sentire ogni 25 secondi.
    fn orfano(&self) {
        let dopo = Duration::from_secs(std::env::var("THECHAT_ORFANO").ok().and_then(|v| v.parse().ok()).unwrap_or(60));
        loop {
            std::thread::sleep(dopo / 3);
            crate::memoria::rendi();
            let sola = prendi(&self.viva).is_some_and(|v| v + dopo < Instant::now());
            // sul Mac «resta collegato» tiene viva la finestra, nascosta: senza di lei nessuno mostrerebbe gli avvisi, ne' si vedrebbe che e' acceso
            if sola && !(cfg!(windows) && dati::leggi_impostazioni(&self.cartella).0.vale("resta_acceso")) { self.spegni(); std::process::exit(0) }
        }
    }

    /// Risponde appena la revisione non e' piu' quella che la finestra conosce, o c'e' una chat da aprire o un avviso da
    /// mostrare; se no dopo 25 secondi.
    fn attendi(&self, corpo: &Object) -> Object {
        const ATTESA: Duration = Duration::from_secs(25);
        let nota = corpo.get("revisione").and_then(Value::as_integer).unwrap_or(-1);
        self.e_viva(ATTESA);
        self.online();
        let fino = Instant::now() + ATTESA;
        let mut m = prendi(&self.modello);
        while m.revisione as i64 == nota && prendi(&self.da_aprire).is_none() && prendi(&self.avvisi).is_empty() {
            let manca = fino.saturating_duration_since(Instant::now());
            if manca.is_zero() { break }
            m = self.campana.wait_timeout(m, manca).unwrap_or_else(|e| e.into_inner()).0;
        }
        drop(m);
        let novita = self.novita_per_la_finestra();
        if cfg!(windows) { novita } else { novita.with("avvisi", std::mem::take(&mut *prendi(&self.avvisi))) }
    }

    fn novita_per_la_finestra(&self) -> Object {
        let apri = prendi(&self.da_aprire).take();
        Object::new().with("revisione", prendi(&self.modello).revisione as i64).with("apri", apri.map(|a| a.0)).with("apri_argomento", apri.map(|a| a.1))
    }

    /// I messaggi che la persona ha davanti agli occhi: chi li ha scritti vedra' le due spunte.
    fn letti(&self, corpo: &Object) -> Object {
        let td = corpo.get("chat").and_then(Value::as_integer).and_then(|c| self.di(c));
        if let (Some(td), Some(chat), Some(ids)) = (td, corpo.get("chat"), corpo.get("messaggi")) {
            let da = if corpo.get("argomento").and_then(Value::as_integer).unwrap_or(0) == 0 { "messageSourceChatHistory" } else { "messageSourceForumTopicHistory" };
            td.manda(chiedi("viewMessages").with("chat_id", chat.clone()).with("message_ids", ids.clone()).with("source", chiedi(da)).with("force_read", true));
            // «da leggere», messo a mano, non se ne va coi messaggi letti
            let id = chat.as_integer().unwrap_or(0);
            let segnata = prendi(&self.modello).chat.get(&id).is_some_and(|c| c.segnata);
            if segnata { td.manda(chiedi("toggleChatIsMarkedAsUnread").with("chat_id", id).with("is_marked_as_unread", false)) }
        }
        Object::new().with("ok", true)
    }

    /// Le emoji usate di recente, dall'ultima. Con `usata` quella passa davanti.
    fn emoji(&self, corpo: &Object) -> Object {
        let p = self.cartella.join("emoji.json");
        let mut v: Vec<String> = dati::leggi_testo(&p).and_then(|t| json::parse(&t).ok()).and_then(|o| Some(o.as_object()?.get("usate")?.as_list()?.iter().filter_map(Value::as_str).map(str::to_string).collect())).unwrap_or_default();
        if let Some(u) = corpo.get("usata").and_then(Value::as_str).filter(|u| emoji::esiste(u)) {
            v.retain(|x| x != u);
            v.insert(0, u.into());
            v.truncate(emoji::USATE);
            // se il disco non la prende si perde solo l'ordine
            let _ = dati::scrivi(&p, &(json::indented(&Object::new().with("schema", dati::SCHEMA).with("usate", v.clone()).into()) + "\n"));
        }
        Object::new().with("ok", true).with("usate", v)
    }

    /// La persona ha cominciato ad ascoltare un vocale: chi l'ha mandato lo sapra', come con le app ufficiali.
    fn ascoltato(&self, corpo: &Object) -> Object {
        let td = corpo.get("chat").and_then(Value::as_integer).and_then(|c| self.di(c));
        if let (Some(td), Some(chat), Some(m)) = (td, corpo.get("chat"), corpo.get("messaggio")) { td.manda(chiedi("openMessageContent").with("chat_id", chat.clone()).with("message_id", m.clone())) }
        Object::new().with("ok", true)
    }

    /// Scarica un file e aspetta che ci sia: serve agli sticker del pannello, che non stanno in un messaggio.
    fn file(&self, corpo: &Object) -> Object {
        let td = corpo.get("file_id").and_then(Value::as_integer).and_then(|f| self.di(f));
        let r = td.zip(corpo.get("file_id").cloned()).and_then(|(td, f)| td.domanda(chiedi("downloadFile").with("file_id", f).with("priority", 16i64).with("offset", 0i64).with("limit", 0i64).with("synchronous", true), Duration::from_secs(70)).ok());
        let percorso = r.as_ref().and_then(|f| f.get("local")).and_then(Value::as_object).and_then(|l| l.get("path")).and_then(Value::as_str).unwrap_or("").to_string();
        Object::new().with("ok", !percorso.is_empty()).with("percorso", percorso)
    }

    /// Comincia a scaricare un file, o smette. Non aspetta: a che punto e' lo dice la vista.
    fn scarica(&self, corpo: &Object) -> Object {
        let td = corpo.get("file_id").and_then(Value::as_integer).and_then(|f| self.di(f));
        if let (Some(td), Some(f)) = (td, corpo.get("file_id").cloned()) {
            td.manda(if vero(corpo, "smetti") { chiedi("cancelDownloadFile").with("file_id", f).with("only_if_pending", false) }
                else { chiedi("downloadFile").with("file_id", f).with("priority", 32i64).with("offset", 0i64).with("limit", 0i64).with("synchronous", false) });
            prendi(&self.modello).revisione += 1;
            self.campana.notify_all();
        }
        Object::new().with("ok", true)
    }

    /// Chiude i database dei due servizi con garbo.
    pub fn spegni(&self) {
        self.spegne.store(true, Ordering::Relaxed);
        let accesi: Vec<Arc<Td>> = self.td.iter().filter_map(|t| prendi(t).clone()).collect();
        let pulire = !dati::leggi_impostazioni(&self.cartella).0.vale("tieni_file");
        for td in &accesi {
            if pulire { let _ = td.domanda(C::svuota(true, 0), Duration::from_secs(10)); }
            td.manda(chiedi("close"));
        }
        // un servizio dice «chiuso» solo quando ha gia' salvato i suoi archivi; il limite e' per uno che non risponde piu'
        for _ in 0..50 {
            let accesi = [WHATSAPP, TELEGRAM].map(|q| prendi(&self.td[q]).is_some());
            if prendi(&self.modello).servizi.iter().zip(accesi).all(|(s, acceso)| !acceso || matches!(s.accesso, Accesso::Chiuso | Accesso::Spento)) { break }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    // ---- HTTP -----------------------------------------------------------------------------

    /// Chi risponde a questa porta, a chiunque lo chieda. Le prove le sa fare solo chi ha le chiavi, e non le svelano.
    fn chi(&self, ciao: &str) -> Object {
        let o = Object::new().with("program", "thechat").with("version", A::VERSION).with("data", self.cartella.display().to_string());
        if ciao.is_empty() || ciao.len() > 100 { return o }
        o.with(Quale::Terminale.prova(), chiave::prova(&self.chiave_terminale, ciao)).with(Quale::Finestra.prova(), chiave::prova(&self.chiave_finestra, ciao))
    }

    fn risposta(self: &Arc<Self>, metodo: &str, via: &str, t: &Testate, corpo: &[u8]) -> Result<Object, Rifiuto> {
        // una pagina aperta in un browser non deve poter comandare il motore
        if !["127.0.0.1", "localhost"].contains(&t.host.rsplit_once(':').map_or(t.host.as_str(), |x| x.0)) { return Err(Rifiuto(403, "only requests to 127.0.0.1 or localhost are answered".into())) }
        let (nuda, domanda) = via.split_once('?').unwrap_or((via, ""));
        if metodo == "GET" && nuda == "/who" { return Ok(self.chi(domanda.strip_prefix("hello=").unwrap_or(""))) }
        let (riservata, stato) = (DELLA_FINESTRA.contains(&via), metodo == "GET" && via == "/status");
        if !stato && (metodo != "POST" || !(riservata || ["/commands", "/inspect"].contains(&via))) { return Err(Rifiuto(404, format!("no {metodo} {via} here; there is: {VIE}"))) }
        let finestra = chiave::uguale(&t.finestra, &self.chiave_finestra);
        let estraneo = || Rifiuto(403, "this is for the window only: its key is missing or is not the one of this engine".into());
        if riservata && !finestra { return Err(estraneo()) }
        if !finestra && !chiave::uguale(&t.terminale, &self.chiave_terminale) { return Err(Rifiuto(403, "only the programs of this user are answered: the key is missing or is not the one of this engine".into())) }
        if stato { return Ok(self.stato()) }
        if !t.contenuto.split(';').next().unwrap_or("").trim().eq_ignore_ascii_case("application/json") { return Err(Rifiuto(415, "a POST needs Content-Type: application/json".into())) }
        let Some(Ok(Value::Object(o))) = dati::in_testo(corpo.to_vec()).map(|t| json::parse(&t)) else { return Err(Rifiuto(400, "the body is not a JSON object".into())) };
        if vero(&o, "finestra") && !finestra { return Err(estraneo()) }
        Ok(match via {
            "/commands" => self.comandi(&o)?,
            "/inspect" => self.inspect(&o),
            "/accesso" => self.accesso(&o),
            "/vista" => self.vista(&o),
            "/letti" => self.letti(&o),
            "/ascoltato" => self.ascoltato(&o),
            "/emoji" => self.emoji(&o),
            "/file" => self.file(&o),
            "/scarica" => self.scarica(&o),
            "/revisione" => self.revisione(&o),
            "/attendi" => self.attendi(&o),
            _ => Object::new().with("ok", true),
        })
    }

    fn servi(self: &Arc<Self>, c: TcpStream) -> std::io::Result<()> {
        c.set_read_timeout(Some(Duration::from_secs(10)))?;
        let mut l = BufReader::new(c.try_clone()?).take(64 << 10);
        let mut riga = String::new();
        l.read_line(&mut riga)?;
        let mut p = riga.split_whitespace();
        let (metodo, via) = (p.next().unwrap_or("").to_string(), p.next().unwrap_or("").to_string());
        let (mut t, mut lungo) = (Testate::default(), 0usize);
        loop {
            let mut r = String::new();
            if l.read_line(&mut r)? == 0 || r.trim().is_empty() { break }
            if let Some((k, v)) = r.split_once(':') {
                let (e, v) = (|n: &str| k.eq_ignore_ascii_case(n), v.trim());
                if e("host") { t.host = v.into() } else if e("content-type") { t.contenuto = v.into() } else if e("content-length") { lungo = v.parse().unwrap_or(0) }
                else if e(Quale::Finestra.testata()) { t.finestra = v.into() } else if e(Quale::Terminale.testata()) { t.terminale = v.into() }
            }
        }
        let mut corpo = Vec::new();
        if lungo <= MASSIMO { l.set_limit(lungo as u64); l.read_to_end(&mut corpo)?; }
        let esito = catch_unwind(AssertUnwindSafe(|| if lungo > MASSIMO { Err(Rifiuto(413, "the body is too large".into())) } else { self.risposta(&metodo, &via, &t, &corpo) }));
        let (stato, o) = match esito {
            Ok(Ok(o)) => (200, o),
            Ok(Err(Rifiuto(s, x))) => (s, errore(&CommandError::new(format!("thechat engine: {x}")))),
            Err(g) => {
                let cosa = g.downcast_ref::<String>().cloned().or_else(|| g.downcast_ref::<&str>().map(|x| x.to_string())).unwrap_or_default();
                (500, errore(&CommandError::new("thechat engine: a fault of the program".into())).with("fault", cosa))
            }
        };
        // la chat da aprire si da' una volta sola: se la finestra che aspettava si e' chiusa, resta per la prossima
        if via == "/attendi" && andato(&c) {
            if let Some(chat) = o.get("apri").and_then(Value::as_integer) {
                prendi(&self.da_aprire).get_or_insert((chat, o.get("apri_argomento").and_then(Value::as_integer).unwrap_or(0)));
                self.campana.notify_all();
            }
            return Ok(())
        }
        let b = json::compact(&o.into()) + "\n";
        let mut c = c;
        c.write_all(format!("HTTP/1.1 {stato} -\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}", b.len()).as_bytes())?;
        c.flush()?;
        // il ponte di WhatsApp eredita le connessioni aperte mentre nasce: senza questo chi legge fino alla fine aspetterebbe lui
        let _ = c.shutdown(std::net::Shutdown::Both);
        // la finestra spegne solo il motore che ha avviato lei: quello acceso a mano resta
        if stato == 200 && via == "/spegni" && std::env::var_os("THECHAT_FINESTRA").is_some() { self.spegni(); std::process::exit(0) }
        Ok(())
    }
}

/// Se chi ha fatto la domanda ha chiuso la connessione.
fn andato(c: &TcpStream) -> bool {
    if c.set_nonblocking(true).is_err() { return true }
    let via = match c.peek(&mut [0]) { Ok(n) => n == 0, Err(e) => e.kind() != std::io::ErrorKind::WouldBlock };
    via || c.set_nonblocking(false).is_err()
}

/// `thechat-engine`: in primo piano, finche' non lo si ferma. Una riga quando e' pronto, e nient'altro.
pub fn main(argomenti: &[String]) -> i32 {
    // l'OpenSSL dentro TDLib cercherebbe la sua configurazione nella cartella di Homebrew, che non e' nostra
    // SAFETY: e' la prima riga del programma, gli altri fili non ci sono ancora.
    #[cfg(target_os = "macos")]
    unsafe { std::env::set_var("OPENSSL_CONF", "/dev/null"); std::env::set_var("OPENSSL_MODULES", "/dev/null") }
    if !argomenti.is_empty() { eprintln!("thechat-engine: it takes no arguments; the port is in THECHAT_PORT, the data folder in THECHAT_DATA"); return 1 }
    let porta = match canale::porta() { Ok(p) => p, Err(v) => { eprintln!("thechat-engine: THECHAT_PORT: given {}, accepted: a port from 1 to 65535", C::jv(&v.into())); return 1 } };
    let Ok(ascolta) = TcpListener::bind(("127.0.0.1", porta)) else { eprintln!("thechat-engine: port {porta} is taken: an engine is already on, or choose another port with THECHAT_PORT"); return 1 };
    let cartella = dati::cartella(None);
    if let Err(e) = dati::prepara(&cartella) { eprintln!("thechat-engine: {}: {e}", cartella.display()) }
    dati::ferma_lingua(&cartella);
    lingua::scegli(dati::leggi_impostazioni(&cartella).0.lingua);
    // la porta e' gia' nostra: un secondo motore, che non parte, non cambia le chiavi del primo
    let (finestra, terminale) = match (chiave::nuova(), chiave::nuova()) { (Ok(f), Ok(t)) => (f, t), (Err(e), _) | (_, Err(e)) => { eprintln!("thechat-engine: no random numbers: {e}"); return 1 } };
    for (q, k) in Quale::TUTTE.into_iter().zip([&finestra, &terminale]) {
        if let Err(e) = chiave::scrivi(&cartella, q, k) { eprintln!("thechat-engine: {}: a key was not written, the window or the terminal will not be recognized: {e}", cartella.display()) }
    }
    let m = Motore::nuovo(cartella, finestra, terminale);
    for e in [m.accendi_telegram(), m.accendi_whatsapp()].into_iter().filter_map(Result::err) { eprintln!("thechat-engine: {e}") }
    println!("thechat engine on 127.0.0.1:{porta}");
    let _ = std::io::stdout().flush();
    m.vocali_vecchi();
    if std::env::var_os("THECHAT_FINESTRA").is_some() { let m = m.clone(); std::thread::spawn(move || m.orfano()); }
    for c in ascolta.incoming().flatten() {
        let m = m.clone();
        std::thread::spawn(move || { let _ = m.servi(c); });
    }
    0
}

#[cfg(test)]
mod prove {
    #[test]
    fn base64() {
        assert_eq!(["", "f", "fo", "foo", "foob"].map(|t| super::C::in_base64(t.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    }
}
