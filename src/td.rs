//! I COLLEGAMENTI: TDLib, la libreria ufficiale di Telegram (`tdlib/tdjson.dll`; sul Mac `libtdjson.dylib`), e il ponte di WhatsApp, un processo
//! a parte (`whatsapp/`) che parla lo stesso dialetto a righe. Richieste e risposte in JSON.
//! Un filo solo riceve; chi chiede aspetta la sua risposta, riconosciuta da `@extra`.
use std::collections::HashMap;
use std::ffi::{c_char, c_double, c_int, CStr, CString};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicI32, AtomicI64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use crate::json::{self, Object, Value};
use crate::lingua::{tr, traduci};
use crate::trf;

type Crea = unsafe extern "C" fn() -> c_int;
type Manda = unsafe extern "C" fn(c_int, *const c_char);
type Ricevi = unsafe extern "C" fn(c_double) -> *const c_char;
type Esegui = unsafe extern "C" fn(*const c_char) -> *const c_char;

/// Un rifiuto del servizio, o del collegamento (codice 0).
#[derive(Clone, Debug, PartialEq)]
pub struct Errore { pub codice: i64, pub testo: String }

type Attese = Arc<Mutex<HashMap<i64, mpsc::Sender<Object>>>>;

enum Via {
    Libreria { cliente: AtomicI32, crea: Crea, manda: Manda },
    /// L'ingresso del processo: quando si chiude, il processo finisce.
    Processo(Mutex<Option<ChildStdin>>),
}

pub struct Td { via: Via, nome: &'static str, attese: Attese, numero: AtomicI64 }

/// Una risposta va a chi l'aspetta, il resto e' una novita'.
fn smista(testo: &str, attese: &Attese, novita: &impl Fn(Object)) {
    let Ok(Value::Object(o)) = json::parse(testo) else { return };
    match o.get("@extra").and_then(Value::as_integer) {
        Some(n) => if let Some(chi) = attese.lock().unwrap().remove(&n) { let _ = chi.send(o); },
        None => novita(o),
    }
}

/// Una richiesta: `chiedi("getMe")`, poi `.with("chiave", valore)`.
pub fn chiedi(tipo: &str) -> Object { Object::new().with("@type", tipo) }

/// Il tipo di un oggetto di TDLib.
pub fn tipo(o: &Object) -> &str { o.get("@type").and_then(Value::as_str).unwrap_or("") }

fn in_c(o: Object) -> Result<CString, Errore> {
    CString::new(json::compact(&o.into())).map_err(|_| Errore { codice: 0, testo: tr("carattere non valido nella richiesta").into() })
}

type Funzioni = (Crea, Manda, Ricevi, Esegui);

#[cfg(windows)]
fn apri_libreria(dll: &Path) -> Result<Funzioni, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::{s, PCSTR, PCWSTR};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR, LOAD_LIBRARY_SEARCH_SYSTEM32};
    let largo: Vec<u16> = dll.as_os_str().encode_wide().chain([0]).collect();
    // SAFETY: percorso assoluto terminato da zero; le firme sono quelle di `td_json_client.h`; la libreria non si scarica mai.
    unsafe {
        let m = LoadLibraryExW(PCWSTR(largo.as_ptr()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32)
            .map_err(|e| trf!("TDLib non si apre ({}): {}", dll.display(), e.message()))?;
        let trova = |nome: PCSTR| GetProcAddress(m, nome).ok_or_else(|| tr("TDLib: manca una funzione").to_string());
        Ok((
            std::mem::transmute::<_, Crea>(trova(s!("td_create_client_id"))?),
            std::mem::transmute::<_, Manda>(trova(s!("td_send"))?),
            std::mem::transmute::<_, Ricevi>(trova(s!("td_receive"))?),
            std::mem::transmute::<_, Esegui>(trova(s!("td_execute"))?),
        ))
    }
}

#[cfg(target_os = "macos")]
fn apri_libreria(dylib: &Path) -> Result<Funzioni, String> {
    // un nome senza cartella farebbe cercare la libreria in giro per il sistema
    let intero = std::path::absolute(dylib).map_err(|e| e.to_string())?;
    // SAFETY: le firme sono quelle di `td_json_client.h`; la libreria non si scarica mai (`forget`).
    unsafe {
        let m = libloading::Library::new(&intero).map_err(|e| trf!("TDLib non si apre ({}): {}", intero.display(), e))?;
        let manca = |_| tr("TDLib: manca una funzione").to_string();
        let f = (
            *m.get::<Crea>(b"td_create_client_id\0").map_err(manca)?,
            *m.get::<Manda>(b"td_send\0").map_err(manca)?,
            *m.get::<Ricevi>(b"td_receive\0").map_err(manca)?,
            *m.get::<Esegui>(b"td_execute\0").map_err(manca)?,
        );
        std::mem::forget(m);
        Ok(f)
    }
}

impl Td {
    /// Carica la libreria e fa partire il filo che riceve: `novita` ha ogni aggiornamento, nell'ordine di TDLib.
    /// Da chiamare una volta sola nel processo: `td_receive` non ammette due fili.
    pub fn accendi(dll: &Path, novita: impl Fn(Object) + Send + 'static) -> Result<Td, String> {
        let (crea, manda, ricevi, esegui) = apri_libreria(dll)?;
        // il registro di TDLib scriverebbe richieste e numeri di telefono: spento prima di tutto
        for r in [chiedi("setLogStream").with("log_stream", chiedi("logStreamEmpty")), chiedi("setLogVerbosityLevel").with("new_verbosity_level", 0i64)] {
            let r = in_c(r).map_err(|e| e.testo)?;
            // SAFETY: `r` vale per tutta la chiamata.
            unsafe { esegui(r.as_ptr()) };
        }
        let attese: Attese = Arc::default();
        let del_filo = attese.clone();
        std::thread::Builder::new().name("telegram".into()).spawn(move || loop {
            // SAFETY: questo e' l'unico filo che riceve; il testo vale fino alla prossima chiamata, e si copia subito.
            let testo = unsafe {
                let p = ricevi(30.0);
                if p.is_null() { continue }
                CStr::from_ptr(p).to_string_lossy().into_owned()
            };
            smista(&testo, &del_filo, &novita);
        }).map_err(|e| e.to_string())?;
        let td = Td { via: Via::Libreria { cliente: AtomicI32::new(0), crea, manda }, nome: "Telegram", attese, numero: AtomicI64::new(1) };
        td.rinasci();
        Ok(td)
    }

    /// Avvia il ponte di WhatsApp. Alla fine del processo arriva una novita' sola: `ponteFinito`.
    pub fn accendi_ponte(programma: &Path, novita: impl Fn(Object) + Send + 'static) -> Result<Td, String> {
        let mut comando = Command::new(programma);
        comando.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const SENZA_FINESTRA: u32 = 0x0800_0000;
            comando.creation_flags(SENZA_FINESTRA);
        }
        let mut figlio = comando.spawn()
            .map_err(|e| trf!("il collegamento a WhatsApp non parte ({}): {}", programma.display(), e))?;
        let (ingresso, uscita) = (figlio.stdin.take(), figlio.stdout.take().ok_or(tr("senza uscita"))?);
        let attese: Attese = Arc::default();
        let del_filo = attese.clone();
        std::thread::Builder::new().name("whatsapp".into()).spawn(move || {
            let (mut uscita, mut riga) = (BufReader::new(uscita), String::new());
            while uscita.read_line(&mut riga).is_ok_and(|n| n > 0) {
                smista(&riga, &del_filo, &novita);
                riga.clear();
            }
            let _ = figlio.wait();
            del_filo.lock().unwrap().clear();   // chi aspettava smette subito
            novita(chiedi("ponteFinito"));
        }).map_err(|e| e.to_string())?;
        Ok(Td { via: Via::Processo(Mutex::new(ingresso)), nome: "WhatsApp", attese, numero: AtomicI64::new(1) })
    }

    /// Il processo del ponte finisce da solo quando non ha piu' chi gli parla.
    pub fn lascia(&self) { if let Via::Processo(p) = &self.via { p.lock().unwrap().take(); } }

    fn passa(&self, testo: &CStr) {
        match &self.via {
            // SAFETY: `testo` vale per tutta la chiamata; TDLib ne fa una copia.
            Via::Libreria { cliente, manda, .. } => unsafe { manda(cliente.load(Ordering::Relaxed), testo.as_ptr()) },
            Via::Processo(p) => if let Some(p) = p.lock().unwrap().as_mut() {
                let _ = p.write_all(&[testo.to_bytes(), b"\n"].concat()).and_then(|()| p.flush());
            },
        }
    }

    /// Un cliente nuovo: all'inizio, e dopo che il precedente si e' chiuso (uscita dall'account).
    pub fn rinasci(&self) {
        // SAFETY: nessun parametro.
        if let Via::Libreria { cliente, crea, .. } = &self.via { cliente.store(unsafe { crea() }, Ordering::Relaxed) }
        // TDLib non manda novita' finche' non riceve una richiesta
        self.manda(chiedi("getOption").with("name", "version"));
    }

    /// Manda una richiesta e aspetta la risposta. MAI dal filo delle novita': aspetterebbe se stesso.
    pub fn domanda(&self, richiesta: Object, attesa: Duration) -> Result<Object, Errore> {
        let n = self.numero.fetch_add(1, Ordering::Relaxed);
        let testo = in_c(richiesta.with("@extra", n))?;
        let (manda, ricevi) = mpsc::channel();
        self.attese.lock().unwrap().insert(n, manda);
        self.passa(&testo);
        let Ok(o) = ricevi.recv_timeout(attesa) else {
            self.attese.lock().unwrap().remove(&n);
            return Err(Errore { codice: 0, testo: trf!("{} non ha risposto in tempo", self.nome) });
        };
        if tipo(&o) == "error" {
            return Err(Errore {
                codice: o.get("code").and_then(Value::as_integer).unwrap_or(0),
                testo: traduci(o.get("message").and_then(Value::as_str).unwrap_or("errore")),
            });
        }
        Ok(o)
    }

    /// Manda senza aspettare: l'esito arriva con le novita'.
    pub fn manda(&self, richiesta: Object) {
        if let Ok(t) = in_c(richiesta) { self.passa(&t) }
    }
}
