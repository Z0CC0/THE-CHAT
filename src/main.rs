// THE CHAT — la finestra, su Windows e sul Mac (Slint). Disegna cio' che le dice il motore (`thechat-engine`), e gli manda
// gli stessi comandi del terminale. Con Telegram non parla mai lei.

use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

use slint::{ComponentHandle, Model, ModelRc, SharedPixelBuffer, SharedString, VecModel};
use the_chat::canale::{self, Muto};
use the_chat::comandi::id_chat;
use the_chat::json::{Object, Value};
use the_chat::lingua::{self, tr};
use the_chat::{emoji, link, trf, vocale};
use the_chat::telegram::{servizio_di, NOMI, TELEGRAM, WHATSAPP};
use the_chat::{pc, sistema};

slint::include_modules!();

#[cfg(feature = "discord")]
mod discord;
#[cfg_attr(target_os = "macos", path = "filmato_mac.rs")]
mod filmato;
mod microfono;
mod prove;
#[cfg_attr(target_os = "macos", path = "sistema_mac.rs")]
mod sistema;
mod sticker;

/// Quanti messaggi si chiedono aprendo una chat, e ogni volta che si sale.
const PAGINA: usize = 40;
/// Quanti se ne tengono al massimo: salendo ancora, la finestra scorre sulla storia e lascia andare quelli lontani.
const FINESTRA: usize = 120;

type Pixel = SharedPixelBuffer<slint::Rgba8Pixel>;

/// Quante volte si muove uno sticker prima di fermarsi: sempre in moto terrebbe sveglio il processore. Un clic lo fa ripartire.
const GIRI: usize = 3;
/// Il lato di uno sticker nella chat e nel pannello, come in `ui/`.
const LATO_STICKER: (f32, f32) = (168.0, 74.0);

/// Uno sticker della chat aperta: il suo posto in `Stato.sticker`, e se si vede e si muove.
#[derive(Default)]
struct Figura { posto: usize, percorso: String, si_vede: bool, /* si e' fermato perche' la finestra non era davanti */ interrotto: bool, moto: Option<Arc<AtomicBool>> }

/// Un file che la persona ha chiesto: cosa farne quando arriva, quale guasto si conosceva gia', e se lo si e' visto scendere.
#[derive(Clone, Copy)]
struct Atteso { id: i64, fine: Fine, giro: i64, visto: bool }

/// Cio' che si sta facendo sopra la casella.
#[derive(Clone, PartialEq)]
enum Sopra { Niente, Rispondi(i64), Modifica(i64), /** e a quale messaggio risponde */ File(String, Option<i64>) }
impl Sopra {
    fn file(&self) -> Option<&str> { if let Sopra::File(f, _) = self { Some(f) } else { None } }
    fn risposta(&self) -> Option<i64> { match self { Sopra::Rispondi(a) => Some(*a), Sopra::File(_, a) => *a, _ => None } }
}

/// Cio' che c'e' negli appunti, per la casella.
enum Copiato {
    /// I percorsi, come li da' il sistema.
    File(Vec<String>),
    Png(Vec<u8>),
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    Immagine(image::DynamicImage),
    /// Testo, o niente: ci pensa la casella.
    Altro,
}

/// Cosa elenca la barra: le chat, le archiviate, o gli argomenti di un gruppo.
#[derive(Clone, Copy, PartialEq)]
enum Luogo { Chat, Archivio, Gruppo(i64) }

/// Cosa fare di un file, appena e' arrivato.
#[derive(Clone, Copy, PartialEq)]
enum Fine { Suona, Ascolta, Allarga, Apri, Cartella, Salva }

struct Finestra {
    ui: slint::Weak<Principale>,
    sveglia: mpsc::Sender<Sveglia>,
    giro: Giro,
    /// L'ultima vista arrivata dal motore.
    vista: Object,
    /// La bozza che il motore conosce per la chat aperta: se nella casella c'e' altro, l'ha scritto la persona.
    bozza_nota: String,
    sopra: Sopra,
    foto: HashMap<String, Option<slint::Image>>,
    /// Il codice QR disegnato adesso.
    codice: String,
    voci: Vec<VoceChat>,
    /// Chi il motore ha trovato cercando, e quale ricerca e' (cambia a ogni lettera).
    trovati: Vec<Object>,
    trovate: Vec<VoceTrovata>,
    cerca_giro: u64,
    /// Il sondaggio che si sta creando: la domanda e le scelte.
    nuovo: (String, Vec<String>),
    nuove_scelte: std::rc::Rc<VecModel<SharedString>>,
    messaggi: Vec<Messaggio>,
    /// Le righe che la finestra mostra: si toccano una per una, cosi' un messaggio che arriva non toglie il testo scelto.
    righe: Rc<VecModel<Messaggio>>,
    letti: i64,
    /// I messaggi fissati della chat aperta, e quale mostra la striscia in alto.
    fissati: Vec<(i64, String)>,
    fissato: usize,
    /// Il messaggio a cui si vuole andare, finche' non e' fra quelli caricati.
    vai: i64,
    /// Quante volte di fila la storia non e' arrivata.
    guasti: u32,
    avvisi: u64,
    luogo: Luogo,
    /// Da dove si e' entrati in un gruppo: li' riporta la freccia.
    prima: Luogo,
    /// I file che la persona ha chiesto e non sono ancora arrivati.
    attesi: Vec<Atteso>,
    figure: HashMap<i64, Figura>,
    quadri: Rc<VecModel<slint::Image>>,
    /// Il pannello degli sticker: i pacchetti, cio' che si vede (id e percorso), cosa si e' gia' chiesto, e quale elenco e' (cambia a ogni caricamento).
    pacchetti: Vec<Option<i64>>,
    elenco: Vec<(i64, String)>,
    elenco_visto: std::collections::HashSet<usize>,
    elenco_giro: u64,
    /// Il vocale o l'audio che si sta ascoltando.
    /// L'ultimo e' un numero sempre nuovo: distingue lo stesso audio fatto ripartire.
    audio: Option<(i64, mpsc::Sender<filmato::Ordine>, u64)>,
    ascolti: u64,
    /// Il vocale che si sta registrando.
    registra: Option<mpsc::Sender<microfono::Fine>>,
    /// La gif che gira: messaggio, e il segno per fermarla.
    gira: Option<(i64, Arc<AtomicBool>)>,
    /// La foto grande, o il video, sopra la chat (0: nessuno).
    visore: i64,
    /// Il video che suona nel visore.
    video: Option<mpsc::Sender<filmato::Ordine>>,
    /// Le scelte prese in un sondaggio che ne accetta piu' d'una, prima di «Vota»: il messaggio, e quali (da 0).
    scheda: Option<(i64, Vec<usize>)>,
    /// Un voto e' partito: finche' non torna, un altro clic non ne manda un secondo.
    votando: bool,
}

/// Cio' che il filo che ascolta il motore deve chiedere.
#[derive(Clone, Default)]
struct Giro { chat: i64, argomento: i64, gruppo: i64, quanti: usize, /* il messaggio attorno a cui si legge; 0: gli ultimi */ perno: i64, attiva: bool, subito: bool }

/// Cio' che fa muovere quel filo: la persona, o il motore.
/// Chi fa partire la ricerca: ogni lettera, Invio, o la scelta di dove cercare (0 la rubrica, 1 Telegram).
#[derive(Clone, Copy)]
enum Cerca { Scritto, Invio, In(i32) }

enum Sveglia { Giro(Giro), Cambiato { apri: i64, argomento: i64, nuovo: bool } }

/// La finestra si sta chiudendo: un motore che si spegne non va riacceso.
static CHIUDO: AtomicBool = AtomicBool::new(false);

thread_local! { static F: RefCell<Option<Finestra>> = const { RefCell::new(None) }; }

/// Quando non si disegna piu' da qualche secondo, le riserve di Skia (lettere, emoji e immagini gia' disegnate) si svuotano.
fn alleggerisci() {
    thread_local! { static FRA: slint::Timer = slint::Timer::default(); }
    FRA.with(|t| t.start(slint::TimerMode::SingleShot, Duration::from_secs(4), || { skia_safe::graphics::purge_all_caches(); the_chat::memoria::rendi() }));
}

/// Il lavoro sullo stato della finestra; sta tutto nel filo dell'interfaccia.
fn con<R>(f: impl FnOnce(&mut Finestra, &Principale) -> R) -> Option<R> {
    F.with_borrow_mut(|x| { let x = x.as_mut()?; let ui = x.ui.upgrade()?; Some(f(x, &ui)) })
}

fn t<'a>(o: &'a Object, k: &str) -> &'a str { o.get(k).and_then(Value::as_str).unwrap_or("") }
fn n(o: &Object, k: &str) -> i64 { o.get(k).and_then(Value::as_integer).unwrap_or(0) }
fn b(o: &Object, k: &str) -> bool { matches!(o.get(k), Some(Value::Bool(true))) }
fn lista<'a>(o: &'a Object, k: &str) -> Vec<&'a Object> { o.get(k).and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_object).collect() }

/// `chat`, o `chat:argomento`.
fn nome_id(chat: i64, argomento: i64) -> SharedString { if argomento == 0 { chat.to_string() } else { format!("{chat}:{argomento}") }.into() }
fn leggi_id(id: &str) -> (i64, i64) {
    let (c, a) = id.split_once(':').unwrap_or((id, "0"));
    (c.parse().unwrap_or(0), a.parse().unwrap_or(0))
}

/// Quali scelte di un sondaggio sono mie, da 0.
fn mie(voto: &Object) -> Vec<usize> { lista(voto, "scelte").iter().enumerate().filter(|(_, s)| b(s, "mia")).map(|(i, _)| i).collect() }

fn quanto_pesa(byte: i64) -> String {
    let (n, u) = match byte { ..1024 => return format!("{byte} B"), ..1_048_576 => (byte as f64 / 1024.0, "KB"), ..1_073_741_824 => (byte as f64 / 1_048_576.0, "MB"), _ => (byte as f64 / 1_073_741_824.0, "GB") };
    if n < 10.0 { format!("{n:.1} {u}").replace('.', if lingua::italiano() { "," } else { "." }) } else { format!("{n:.0} {u}") }
}

fn iniziali(nome: &str) -> SharedString {
    nome.split_whitespace().filter_map(|p| p.chars().find(|c| c.is_alphanumeric())).take(2).flat_map(char::to_uppercase).collect::<String>().into()
}

/// Il codice QR col suo bordo bianco, a quadretti interi: ingrandito male non si inquadra.
fn disegna_qr(testo: &str) -> Option<slint::Image> {
    const PUNTO: u32 = 5;
    let q = qrcodegen::QrCode::encode_text(testo, qrcodegen::QrCodeEcc::Low).ok()?;
    let lato = (q.size() as u32 + 8) * PUNTO;
    let mut p = Pixel::new(lato, lato);
    for (i, c) in p.make_mut_slice().iter_mut().enumerate() {
        let (x, y) = (i as u32 % lato / PUNTO, i as u32 / lato / PUNTO);
        let v = if q.get_module(x as i32 - 4, y as i32 - 4) { 0 } else { 255 };
        *c = slint::Rgba8Pixel { r: v, g: v, b: v, a: 255 };
    }
    Some(slint::Image::from_rgba8(p))
}

/// Porta le righe a `nuove` toccando solo quelle cambiate, per id.
fn aggiorna(righe: &VecModel<Messaggio>, nuove: &[Messaggio]) {
    for (i, m) in nuove.iter().enumerate() {
        match (i..righe.row_count()).find(|&j| righe.row_data(j).is_some_and(|r| r.id == m.id)) {
            Some(j) => {
                for _ in i..j { righe.remove(i); }
                if righe.row_data(i).as_ref() != Some(m) { righe.set_row_data(i, m.clone()) }
            }
            None => righe.insert(i, m.clone()),
        }
    }
    while righe.row_count() > nuove.len() { righe.remove(nuove.len()); }
}

impl Finestra {
    fn sveglia(&mut self) {
        self.giro.attiva = guarda(&self.ui);
        let _ = self.sveglia.send(Sveglia::Giro(Giro { subito: true, ..self.giro.clone() }));
    }

    /// Il giro com'e', senza guardare se la finestra e' davanti: si sta nascondendo.
    #[cfg(target_os = "macos")]
    fn sveglia_cosi(&self) { let _ = self.sveglia.send(Sveglia::Giro(self.giro.clone())); }

    /// La persona e' arrivata davanti alla chat, o se n'e' andata: si rilegge solo se e' arrivata.
    fn sguardo(&mut self, ui: &Principale) {
        let attiva = guarda(&self.ui);
        if attiva == self.giro.attiva { return }
        self.giro.attiva = attiva;
        let _ = self.sveglia.send(Sveglia::Giro(self.giro.clone()));
        if attiva {
            self.disegna(ui);
            let v: Vec<i64> = self.figure.iter().filter(|f| f.1.si_vede && f.1.interrotto).map(|f| *f.0).collect();
            for id in v { self.muovi(ui, id) }
        }
    }

    fn dice(&mut self, ui: &Principale, errore: &str) {
        self.avvisi += 1;
        let questo = self.avvisi;
        ui.global::<Stato>().set_avviso(errore.into());
        slint::Timer::single_shot(Duration::from_secs(6), move || { con(|f, ui| if f.avvisi == questo { ui.global::<Stato>().set_avviso("".into()) }); });
    }

    /// La foto se e' pronta; altrimenti la prepara un altro filo, rimpicciolita, e poi si ridisegna.
    fn foto(&mut self, percorso: &str, lato: u32) -> (bool, slint::Image) {
        if percorso.is_empty() { return Default::default() }
        let chiave = format!("{lato}:{percorso}");
        if let Some(f) = self.foto.get(&chiave) { return (f.is_some(), f.clone().unwrap_or_default()) }
        self.foto.insert(chiave.clone(), None);
        let percorso = percorso.to_string();
        std::thread::spawn(move || {
            let Some(p) = rimpicciolita(Path::new(&percorso), lato) else { return };
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| { f.foto.insert(chiave, Some(slint::Image::from_rgba8(p))); f.disegna(ui) }); });
        });
        Default::default()
    }

    /// L'immagine minuscola arrivata col messaggio.
    fn mini(&mut self, id: i64, dati: &str) -> (bool, slint::Image) {
        if dati.is_empty() { return Default::default() }
        let f = self.foto.entry(format!("mini:{id}")).or_insert_with(|| {
            let i = image::load_from_memory(&da_base64(dati)?).ok()?.blur(1.2).into_rgba8();
            Some(slint::Image::from_rgba8(Pixel::clone_from_slice(i.as_raw(), i.width(), i.height())))
        });
        (f.is_some(), f.clone().unwrap_or_default())
    }

    /// Porta nella finestra l'ultima vista. Cio' che non e' cambiato non si tocca.
    fn disegna(&mut self, ui: &Principale) {
        alleggerisci();
        let s = ui.global::<Stato>();
        let v = std::mem::take(&mut self.vista);
        // l'accesso del servizio scelto
        let quale = if s.get_servizio() == 0 { WHATSAPP } else { TELEGRAM };
        let servizi = lista(&v, "servizi");
        let vuoto = Object::new();
        let questo = servizi.get(quale).copied().unwrap_or(&vuoto);
        let entrato = |q: usize| servizi.get(q).is_some_and(|x| b(x, "pronto"));
        s.set_whatsapp_dentro(entrato(WHATSAPP));
        s.set_telegram_dentro(entrato(TELEGRAM));
        let pronto = entrato(quale);
        let accesso = t(questo, "accesso");
        let suggerimento = t(questo, "suggerimento");
        let codice = t(questo, "codice");
        if codice != self.codice {
            self.codice = codice.into();
            s.set_qr(disegna_qr(codice).filter(|_| !codice.is_empty()).unwrap_or_default());
            s.set_ha_qr(!codice.is_empty());
        }
        let (passo, detto) = match accesso {
            "serve il codice QR" if codice.is_empty() => ("qr", if suggerimento.is_empty() {
                tr("THE CHAT diventa un dispositivo collegato al tuo WhatsApp, come WhatsApp Web. WhatsApp vieta le app non ufficiali, e può bloccare il numero.").to_string()
            } else { format!("{}{}.", suggerimento[..1].to_uppercase(), &suggerimento[1..]) }),
            "serve il codice QR" => ("qr", tr("Sul telefono: WhatsApp › Impostazioni › Dispositivi collegati › Collega un dispositivo, poi inquadra questo codice.").into()),
            "collegato" => ("", String::new()),
            "mancano api_id e api_hash" => ("api", trf!("Sul sito di Telegram crea un'applicazione (nome a piacere, tipo Desktop) e copia qui api_id e api_hash. Restano su questo {}, cifrati.", pc!())),
            "serve il numero" => ("telefono", tr("Il tuo numero, col prefisso del Paese.").into()),
            "serve il codice" => ("codice", tr("Il codice è arrivato nell'app Telegram del telefono, oppure per SMS.").into()),
            "serve la password" => ("password", if suggerimento.is_empty() { tr("La password della verifica in due passaggi.").into() } else { trf!("La password della verifica in due passaggi. Suggerimento: {}", suggerimento) }),
            "" | "spento" | "in uscita" => ("attesa", tr("Un momento…").into()),
            altro => ("attesa", altro.into()),
        };
        if s.get_passo() != passo { s.set_passo_errore("".into()); }
        s.set_passo(passo.into());
        s.set_passo_detto(detto.into());
        s.set_senza_rete(pronto && !b(questo, "rete"));
        // le impostazioni
        if let Some(i) = v.get("settings").and_then(Value::as_object) {
            misura(ui, t(i, "testi"));
            parla(ui, t(i, "lingua"));
            let sticker = b(i, "sticker");
            if s.get_con_sticker() != sticker {
                s.set_con_sticker(sticker);
                if !sticker { s.set_sticker_aperti(false); self.senza_sticker() }
            }
            s.set_avvisi(b(i, "avvisi")); s.set_suono(b(i, "suono")); s.set_resta_acceso(b(i, "resta_acceso")); s.set_ai_telegram(b(i, "ai_telegram")); s.set_ai_whatsapp(b(i, "ai_whatsapp")); s.set_ai_invia(b(i, "ai_invia")); s.set_scarica_foto(b(i, "scarica_foto")); s.set_tieni_file(b(i, "tieni_file"));
        }
        // l'elenco
        let cerca = s.get_cercato().trim().to_lowercase();
        let tutte = lista(&v, "chat");
        let da_leggere = |q: usize| tutte.iter().filter(|c| servizio_di(n(c, "chat")) == q && !b(c, "silenziata")).map(|c| n(c, "non_letti")).sum::<i64>() as i32;
        s.set_non_letti_telegram(da_leggere(TELEGRAM));
        s.set_non_letti_whatsapp(da_leggere(WHATSAPP));
        let tutte: Vec<_> = tutte.into_iter().filter(|c| servizio_di(n(c, "chat")) == quale).collect();
        let archivio: Vec<_> = tutte.iter().filter(|c| b(c, "archiviata")).collect();
        if archivio.is_empty() && self.luogo == Luogo::Archivio { self.luogo = Luogo::Chat }
        s.set_archiviate(if self.luogo == Luogo::Chat && cerca.is_empty() { archivio.len() as i32 } else { 0 });
        s.set_archiviate_non_letti(archivio.iter().map(|c| n(c, "non_letti")).sum::<i64>() as i32);
        let argomenti = v.get("argomenti").and_then(Value::as_object).filter(|a| self.luogo == Luogo::Gruppo(n(a, "gruppo")));
        s.set_luogo(match self.luogo { Luogo::Chat => "".into(), Luogo::Archivio => tr("Archiviate").into(),
            Luogo::Gruppo(g) => tutte.iter().find(|c| n(c, "chat") == g).map_or(tr("Gruppo"), |c| t(c, "nome")).into() });
        s.set_elenco_vuoto(match (self.luogo, argomenti) {
            (Luogo::Gruppo(_), Some(a)) if !t(a, "errore").is_empty() => format!("Telegram: {}", t(a, "errore")).into(),
            (Luogo::Gruppo(_), a) if a.is_none_or(|a| a.get("lista").and_then(Value::as_list).is_none()) => tr("Un momento…").into(),
            (Luogo::Gruppo(_), _) => tr("Nessun argomento").into(),
            _ => tr("Nessuna chat").into(),
        });
        let in_archivio = self.luogo == Luogo::Archivio;
        let voci: Vec<VoceChat> = if let Luogo::Gruppo(g) = self.luogo {
            argomenti.map(|a| lista(a, "lista")).unwrap_or_default().iter().filter(|a| cerca.is_empty() || t(a, "nome").to_lowercase().contains(&cerca) || t(a, "ultimo").to_lowercase().contains(&cerca)).map(|a| {
                let bozza = !t(a, "bozza").is_empty() && (g, n(a, "id")) != (self.giro.chat, self.giro.argomento);
                VoceChat {
                    id: nome_id(g, n(a, "id")), nome: t(a, "nome").into(), iniziali: iniziali(t(a, "nome")), bozza, ultimo: if bozza { t(a, "bozza").replace('\n', " ").into() } else { t(a, "ultimo").into() },
                    ora: t(a, "ora").into(), non_letti: n(a, "non_letti") as i32, fissata: b(a, "fissato"), silenziata: b(a, "silenziato"), argomento: true, ..Default::default()
                }
            }).collect()
        } else {
            // cercando si guarda dappertutto; altrimenti ogni elenco mostra le sue
            tutte.iter().filter(|c| !cerca.is_empty() || b(c, "archiviata") == in_archivio).filter(|c| cerca.is_empty() || t(c, "nome").to_lowercase().contains(&cerca) || t(c, "ultimo").to_lowercase().contains(&cerca)).map(|c| {
                let (ha_foto, foto) = self.foto(t(c, "foto"), 72);
                let bozza = !t(c, "bozza").is_empty() && (n(c, "chat"), 0) != (self.giro.chat, self.giro.argomento);
                VoceChat {
                    id: n(c, "chat").to_string().into(), nome: t(c, "nome").into(), iniziali: iniziali(t(c, "nome")), bozza, ultimo: if bozza { t(c, "bozza").replace('\n', " ").into() } else { t(c, "ultimo").into() },
                    ora: t(c, "ora").into(), non_letti: n(c, "non_letti") as i32, fissata: b(c, "fissata"), silenziata: b(c, "silenziata"), archiviata: b(c, "archiviata"), gruppo: b(c, "forum"), argomento: false, ha_foto, foto, si_lascia: b(c, "si_lascia"), canale: t(c, "genere") == "canale",
                }
            }).collect()
        };
        // chi non ha gia' la sua riga qui sopra
        let tutta_telegram = quale == TELEGRAM && !cerca.is_empty() && s.get_cerca_modo() == 1;
        let voci = if tutta_telegram { Vec::new() } else { voci };
        let mut titolo = "";
        let trovate: Vec<VoceTrovata> = if cerca.is_empty() { self.trovati.clear(); Vec::new() } else {
            let gia: std::collections::HashSet<String> = voci.iter().map(|v| id_chat(leggi_id(&v.id).0)).collect();
            self.trovati.iter().filter(|o| !gia.contains(t(o, "chat"))).map(|o| {
                let suo = if b(o, "contatto") && !tutta_telegram { tr("Contatti") } else if quale == WHATSAPP { tr("Su WhatsApp") } else { tr("Su Telegram") };
                let genere = match t(o, "genere") { "canale" => tr("Canale"), "gruppo" => tr("Gruppo"), _ => "" };
                let sotto = [genere, t(o, "sotto")].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ");
                VoceTrovata { id: t(o, "id").into(), nome: t(o, "nome").into(), iniziali: iniziali(t(o, "nome")), sotto: sotto.into(), titolo: if std::mem::replace(&mut titolo, suo) == suo { "".into() } else { suo.into() } }
            }).collect()
        };
        if trovate != self.trovate { s.set_trovati(ModelRc::new(VecModel::from(trovate.clone()))); self.trovate = trovate }
        if voci != self.voci { s.set_chat(ModelRc::new(VecModel::from(voci.clone()))); self.voci = voci }
        // la chat aperta
        match v.get("aperta").and_then(Value::as_object).filter(|a| (n(a, "chat"), n(a, "argomento")) == (self.giro.chat, self.giro.argomento)) {
            Some(a) => {
                let questa = nome_id(self.giro.chat, self.giro.argomento);
                let nuova = s.get_aperta() != questa;
                let (ha_foto, foto) = self.foto(t(a, "foto"), 72);
                s.set_aperta_nome(t(a, "nome").into());
                s.set_aperta_iniziali(iniziali(t(a, "nome")));
                s.set_aperta_sotto(t(a, "sotto").into());
                s.set_unisciti(t(a, "unisciti").into());
                s.set_sondaggi(t(a, "sondaggi").into());
                s.set_aperta_ha_foto(ha_foto);
                s.set_aperta_foto(foto);
                let fissati: Vec<_> = lista(a, "fissati").iter().map(|x| (n(x, "id"), t(x, "testo").to_string())).collect();
                if fissati != self.fissati { self.fissati = fissati; self.fissato = 0 }
                self.mostra_fissato(ui);
                // una risposta partita prima di spostarsi, o un guasto senza niente dentro, non tocca cio' che si legge
                if nuova || (n(a, "perno") == self.giro.perno && !(a.get("errore").and_then(Value::as_str).is_some() && lista(a, "messaggi").is_empty())) {
                    let mut m = self.messaggi_di(a, s.get_scarica_foto());
                    // si legge piu' su e ne arrivano: il motore manda gli ultimi, e i piu' vecchi sparirebbero da sotto gli occhi. Se ne chiedono di piu'
                    if !nuova && self.giro.perno == 0 && !s.get_attaccata() && self.messaggi.first().is_some_and(|p| !m.iter().any(|x| x.id == p.id)) {
                        let nuovi = self.messaggi.last().map_or(0, |u| m.iter().rev().take_while(|x| x.id != u.id).count());
                        let servono = self.messaggi.len() + nuovi;
                        if nuovi > 0 && self.giro.quanti < servono { self.giro.quanti = servono; m = self.messaggi.clone(); self.sveglia() }
                    }
                    self.lascia_foto(a);
                    if !m.iter().any(|x| x.id == s.get_ancora()) { s.set_ancora("".into()) }
                    if nuova { self.righe.set_vec(m.clone()); } else if m != self.messaggi { aggiorna(&self.righe, &m) }
                    self.messaggi = m;
                    s.set_altri_vecchi(!b(a, "cima"));
                    s.set_fondo(b(a, "fondo"));
                    s.set_staccata(self.giro.perno != 0);
                    s.set_chiesti(false);
                    self.raggiungi(ui);
                }
                s.set_aperta(questa);
                s.set_aperta_gruppo(if self.giro.argomento != 0 { self.giro.chat.to_string().into() } else { "".into() });
                // la bozza scritta altrove (dall'AI, dal telefono) entra nella casella se la persona non ci ha scritto altro
                let bozza = t(a, "bozza");
                if nuova || (bozza != self.bozza_nota && s.get_bozza() == self.bozza_nota.as_str() && self.sopra == Sopra::Niente) { s.set_bozza(bozza.into()) }
                self.bozza_nota = bozza.into();
                self.segna_letti(a);
            }
            // «manca» lo dice il motore: una trovata cercando non sta nell'elenco, ma c'e'
            None if self.giro.chat == 0 || (pronto && n(&v, "manca") == self.giro.chat) || passo != "" => { (self.giro.chat, self.giro.argomento) = (0, 0); s.set_aperta("".into()); s.set_aperta_gruppo("".into()); }
            None => {}
        }
        self.vista = v;
        self.arrivati(ui);
        if self.visore != 0 { if let Some((_, p)) = self.file_di(self.visore) { s.set_visore_attesa(p.map_or(tr("Un momento…").into(), |p| format!("{p}%")).into()) } }
    }

    fn messaggi_di(&mut self, a: &Object, ui_scarica: bool) -> Vec<Messaggio> {
        let tutti = lista(a, "messaggi");
        let breve: HashMap<i64, String> = tutti.iter().map(|m| (n(m, "id"), format!("{}: {}", if b(m, "mio") { tr("Tu") } else { t(m, "autore") }, if t(m, "testo").is_empty() { format!("[{}]", tr(t(m, "tipo"))) } else { t(m, "testo").replace('\n', " ") }))).collect();
        let mut giorno = String::new();
        tutti.iter().map(|m| {
            let nuovo = t(m, "giorno") != giorno;
            giorno = t(m, "giorno").into();
            let (testo, tipo, file) = (t(m, "testo"), t(m, "tipo"), t(m, "file"));
            let foto_ = tipo == "foto";
            // foto, video e gif hanno il loro riquadro, gia' della misura giusta prima che l'immagine arrivi
            let si_vede = foto_ || (["video", "gif"].contains(&tipo) && !file.is_empty());
            let sticker = if tipo == "sticker" && !file.is_empty() { self.figura(n(m, "id"), t(m, "percorso")) } else { -1 };
            let file = if sticker >= 0 { "" } else { file };
            let guasto = !t(m, "guasto").is_empty() && m.get("percento").and_then(Value::as_integer).is_none();
            let vera = if sticker >= 0 { Default::default() } else { self.foto(t(m, if foto_ { "percorso" } else { "miniatura" }), 640) };
            let (ha_foto, foto) = if vera.0 { vera } else if si_vede { self.mini(n(m, "id"), t(m, "mini")) } else { vera };
            let rapporto = if n(m, "largo") > 0 && n(m, "alto") > 0 { n(m, "alto") as f32 / n(m, "largo") as f32 } else if sticker >= 0 { 1.0 } else { 0.625 };
            let (percento, qui) = (m.get("percento").and_then(Value::as_integer), !t(m, "percorso").is_empty());
            let estensione = Path::new(file).extension().map(|e| e.to_string_lossy().to_uppercase()).filter(|e| e.len() <= 5).unwrap_or_else(|| "FILE".into());
            let voto = self.sondaggio(m);
            let ascolta = ["vocale", "audio"].contains(&tipo) && !file.is_empty();
            Messaggio {
                link: voto.is_none() && !link::trova(testo).is_empty(), ascolta, durata: match (percento, n(m, "secondi")) { (Some(p), _) => format!("{p}%"), (_, 0) => quanto_pesa(n(m, "byte")), (_, s) => minuti(s as f64) }.into(),
                id: n(m, "id").to_string().into(), giorno: if nuovo { giorno.as_str().into() } else { "".into() }, mio: b(m, "mio"), autore: t(m, "nome").into(),
                risposta: match n(m, "risponde_a") { 0 => "".into(), r => breve.get(&r).cloned().unwrap_or_else(|| tr("un messaggio di prima").into()).into() },
                testo: if sticker >= 0 { "".into() } else if testo.is_empty() && file.is_empty() { format!("[{}]", tr(tipo)).into() } else { testo.into() }, di_testo: tipo == "testo", servizio: tipo == "servizio",
                file: match tipo { _ if file.is_empty() => "", "vocale" => tr("Messaggio vocale"), "videomessaggio" => tr("Videomessaggio"), _ => file }.into(),
                sticker, si_vede, rapporto, segno: match (percento, tipo) { (Some(p), _) => format!("{p}%"), _ if guasto && !qui => tr("Non disponibile").into(), (_, "sticker") if sticker >= 0 => tr("Sticker").into(), (_, "gif") => "GIF".into(), (_, "video") if qui => "▶".into(), (_, "video") => format!("▶  {}", quanto_pesa(n(m, "byte"))),
                    (_, "foto") if !qui && !ui_scarica => quanto_pesa(n(m, "byte")), _ => String::new() }.into(), estensione: estensione.into(),
                sotto_file: match percento { Some(p) if b(m, "mio") && !qui => format!("{} · {p}%", quanto_pesa(n(m, "byte"))), Some(p) => trf!("{}% di {} · premi per fermare", p, quanto_pesa(n(m, "byte"))), None => format!("{} · {}", quanto_pesa(n(m, "byte")), if qui { tr("premi per aprire") } else if guasto { tr("non disponibile") } else { tr("premi per scaricare") }) }.into(), ha_foto, foto,
                ora: format!("{}{}{}", if b(m, "fissato") { tr("fissato · ") } else { "" }, if t(m, "stato") == "fallito" { tr("non inviato ") } else if b(m, "modificato") { tr("modificato ") } else { "" }, t(m, "solo_ora")).into(),
                stato: match t(m, "stato") { "in invio" => 1, "inviato" => 2, "letto" => 3, "fallito" => 4, _ => 0 },
                reazioni: m.get("reazioni").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_str).map(|r| r.split(" (").next().unwrap_or(r).replace("❤ ", "❤\u{fe0f} ")).collect::<Vec<_>>().join("   ").into(),
                mia_reazione: m.get("reazioni").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_str).any(|r| r.ends_with(')')), fissato: b(m, "fissato"),
                // su Telegram, in una chat a due, si toglie per tutti anche cio' che ha scritto l'altro
                per_tutti: b(m, "mio") || (servizio_di(self.giro.chat) == TELEGRAM && self.giro.chat > 0),
                inoltrabile: !["sondaggio", "chiamata", "scaduto", "solo dal telefono", "altro", "servizio"].contains(&tipo) && !["in invio", "fallito"].contains(&t(m, "stato")),
                ..voto.unwrap_or_default()
            }
        }).collect()
    }

    /// Un sondaggio: solo i campi suoi, il resto lo mette `messaggi_di`.
    fn sondaggio(&self, m: &Object) -> Option<Messaggio> {
        let v = m.get("voto").and_then(Value::as_object)?;
        let (mie, quante) = (mie(v), n(v, "votanti"));
        let prese = self.scheda.as_ref().filter(|s| s.0 == n(m, "id") && b(v, "si_vota")).map_or(&mie, |s| &s.1);
        let scelte: Vec<Scelta> = lista(v, "scelte").iter().enumerate().map(|(i, s)| Scelta {
            testo: t(s, "testo").into(), voti: if b(v, "conti") { format!("{} · {}%", n(s, "voti"), n(s, "percento")).into() } else { "".into() }, parte: if b(v, "conti") { n(s, "percento") as f32 / 100.0 } else { 0.0 },
            presa: prese.contains(&i), giusta: b(s, "giusta"), sbagliata: b(s, "mia") && matches!(s.get("giusta"), Some(Value::Bool(false))),
        }).collect();
        let detto = [match (b(v, "quiz"), servizio_di(self.giro.chat) == TELEGRAM, b(v, "anonimo")) { (true, _, _) => "Quiz", (_, false, false) => tr("Sondaggio"), (_, true, false) => tr("Sondaggio pubblico"), _ => tr("Sondaggio anonimo") }.to_string(), if b(v, "chiuso") { tr("chiuso").into() } else if b(v, "piu") { tr("più risposte").into() } else { String::new() },
            match quante { 0 => tr("nessun voto").into(), 1 => tr("1 voto").into(), x => trf!("{} voti", x) }];
        let id = SharedString::from(n(m, "id").to_string());
        Some(Messaggio {
            // lo stesso elenco se non e' cambiato: uno nuovo farebbe ridisegnare la riga
            scelte: self.messaggi.iter().find(|x| x.id == id && x.scelte.iter().eq(scelte.iter().cloned())).map_or_else(|| ModelRc::new(VecModel::from(scelte)), |x| x.scelte.clone()),
            sondaggio: true, piu_scelte: b(v, "piu"), si_vota: b(v, "si_vota"), ritira: b(v, "votato") && b(v, "si_vota"), da_votare: *prese != mie, sotto_voto: detto.into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" · ").into(), ..Default::default()
        })
    }

    /// Un clic su una scelta (da 0): con una risposta sola e' gia' il voto, e sulla propria lo ritira.
    fn scegli_voto(&mut self, ui: &Principale, id: i64, quale: usize) {
        let Some(v) = self.vista.get("aperta").and_then(Value::as_object).and_then(|a| lista(a, "messaggi").into_iter().find(|m| n(m, "id") == id)?.get("voto")?.as_object()).cloned() else { return };
        if !b(&v, "si_vota") { if !t(&v, "perche").is_empty() { self.dice(ui, t(&v, "perche")) } return }
        if self.votando { return }
        let mie = mie(&v);
        if !b(&v, "piu") { return self.vota(id, if mie == [quale] { Vec::new() } else { vec![quale] }) }
        let mut prese = self.scheda.take().filter(|s| s.0 == id).map_or(mie, |s| s.1);
        match prese.iter().position(|x| *x == quale) { Some(i) => { prese.remove(i); } None => { prese.push(quale); prese.sort() } }
        self.scheda = Some((id, prese));
        self.disegna(ui);
    }

    fn vota(&mut self, id: i64, quali: Vec<usize>) {
        if std::mem::replace(&mut self.votando, true) { return }
        let p = Object::new().with("chat", id_chat(self.giro.chat)).with("messaggio", id).with("scelte", quali.into_iter().map(|i| i + 1).collect::<Vec<_>>());
        self.comando_e_poi("messaggi.vota", p, move |f, _, _| { f.votando = false; f.scheda.take_if(|s| s.0 == id); });
    }

    /// La storia non e' arrivata: si richiede due volte, poi si dice.
    fn riprova(&mut self, ui: &Principale) {
        let Some(e) = self.vista.get("aperta").and_then(Value::as_object).and_then(|a| a.get("errore")).and_then(Value::as_str).map(str::to_string) else { self.guasti = 0; return };
        self.guasti += 1;
        if self.guasti < 3 { return slint::Timer::single_shot(Duration::from_secs(2), || { con(|f, _| f.sveglia()); }) }
        if self.guasti > 3 { return }
        self.vai = 0;
        ui.global::<Stato>().set_chiesti(false);
        let nome = NOMI[servizio_di(self.giro.chat)];
        self.dice(ui, &if e.starts_with(nome) { e } else { format!("{nome}: {e}") });
    }

    // ---- gli sticker ----
    /// Il posto del suo quadro. Se il file e' appena arrivato e lo sticker si vede, parte.
    fn figura(&mut self, id: i64, percorso: &str) -> i32 {
        if !self.figure.contains_key(&id) {
            let presi: std::collections::HashSet<usize> = self.figure.values().map(|f| f.posto).collect();
            let posto = (0..).find(|i| !presi.contains(i)).unwrap_or(0);
            if posto >= self.quadri.row_count() { self.quadri.push(Default::default()) }
            self.figure.insert(id, Figura { posto, ..Default::default() });
        }
        let f = self.figure.get_mut(&id).expect("appena messa");
        let nuovo = f.percorso != percorso;
        if nuovo { f.percorso = percorso.into() }
        let (posto, parte) = (f.posto as i32, nuovo && f.si_vede);
        if let Some(ui) = self.ui.upgrade().filter(|_| parte) { self.muovi(&ui, id) }
        posto
    }

    /// Spenti: si ferma tutto, e le immagini si liberano.
    fn senza_sticker(&mut self) {
        for f in self.figure.values_mut() { ferma_moto(&mut f.moto) }
        self.figure.clear();
        self.quadri.set_vec(Vec::new());
        alleggerisci();
    }

    fn sticker_si_vede(&mut self, ui: &Principale, id: i64, si: bool) {
        let Some(f) = self.figure.get_mut(&id) else { return };
        if std::mem::replace(&mut f.si_vede, si) == si { return }
        if si { self.muovi(ui, id) } else { ferma_moto(&mut f.moto) }
    }

    /// Il primo quadro si mostra sempre; poi si muove `GIRI` volte, se la finestra e' davanti, e torna al primo.
    fn muovi(&mut self, ui: &Principale, id: i64) {
        let Some(f) = self.figure.get_mut(&id).filter(|f| !f.percorso.is_empty()) else { return };
        ferma_moto(&mut f.moto);
        let fermo = Arc::new(AtomicBool::new(false));
        (f.moto, f.interrotto) = (Some(fermo.clone()), false);
        let (percorso, lato) = (f.percorso.clone(), (LATO_STICKER.0 * ui.window().scale_factor()) as u32);
        std::thread::spawn(move || {
            let libero = Arc::new(AtomicBool::new(true));
            // con `sempre` il quadro non si salta mai
            let mostra = |q: &image::RgbaImage, sempre: bool| {
                if !libero.swap(false, Ordering::Relaxed) && !sempre { return }
                let (libero, fermo, q) = (libero.clone(), fermo.clone(), Pixel::clone_from_slice(q.as_raw(), q.width(), q.height()));
                let _ = slint::invoke_from_event_loop(move || {
                    libero.store(true, Ordering::Relaxed);
                    if fermo.load(Ordering::Relaxed) { return }
                    con(|f, _| if let Some(x) = f.figure.get(&id) { f.quadri.set_row_data(x.posto, slint::Image::from_rgba8(q)) });
                });
            };
            let davanti = || sistema::in_primo_piano() || prove::GUARDA.load(Ordering::Relaxed);
            let Some(mut s) = std::fs::read(&percorso).ok().and_then(|d| sticker::Sticker::apri(d, lato)) else { return };
            let mut primo = None;
            for _ in 0..if s.fermo() { 1 } else { GIRI } {
                let mut ora = std::time::Instant::now();
                while let Some((q, quanto)) = s.prossimo() {
                    if fermo.load(Ordering::Relaxed) { return }
                    mostra(&q, primo.is_none());
                    if primo.is_none() { primo = Some(q) }
                    if s.fermo() { break }
                    if !davanti() {
                        if let Some(q) = &primo { mostra(q, true) }
                        let _ = slint::invoke_from_event_loop(move || { con(|f, _| if let Some(x) = f.figure.get_mut(&id) { x.interrotto = true }); });
                        return;
                    }
                    ora += quanto;
                    std::thread::sleep(ora.saturating_duration_since(std::time::Instant::now()));
                }
            }
            if let Some(q) = primo.filter(|_| !s.fermo()) { mostra(&q, true) }
            let _ = slint::invoke_from_event_loop(alleggerisci);
        });
    }

    /// Il pannello si apre: i recenti, e i pacchetti di chi li ha.
    fn sticker_apri(&mut self, ui: &Principale) {
        self.pacchetti = vec![None];
        ui.global::<Stato>().set_sticker_pacchetti(ModelRc::new(VecModel::from(vec![SharedString::from(tr("Recenti"))])));
        self.sticker_carica(ui, 0);
        let giro = self.elenco_giro;
        elenca("sticker.pacchetti", self.qui(), move |f, ui, v| {
            if f.elenco_giro < giro || f.pacchetti.is_empty() { return }
            let v = v.unwrap_or_default();
            f.pacchetti = std::iter::once(None).chain(v.iter().map(|p| Some(n(p, "id")))).collect();
            ui.global::<Stato>().set_sticker_pacchetti(ModelRc::new(VecModel::from_iter(std::iter::once(tr("Recenti").into()).chain(v.iter().map(|p| SharedString::from(t(p, "nome")))))));
        });
    }

    fn sticker_carica(&mut self, ui: &Principale, quale: usize) {
        let Some(pacchetto) = self.pacchetti.get(quale).copied() else { return };
        self.svuota_elenco(ui);
        let (s, giro) = (ui.global::<Stato>(), self.elenco_giro);
        s.set_sticker_pacchetto(quale as i32);
        s.set_sticker_detto(tr("Un momento…").into());
        let p = match pacchetto { Some(id) => self.qui().with("pacchetto", id), None => self.qui() };
        let whatsapp = servizio_di(self.giro.chat) == WHATSAPP;
        elenca("sticker.list", p, move |f, ui, v| {
            if f.elenco_giro != giro { return }
            let s = ui.global::<Stato>();
            let Ok(v) = v else { return s.set_sticker_detto(tr("Gli sticker non si riescono a leggere.").into()) };
            s.set_sticker_detto(if !v.is_empty() { "" } else if whatsapp { tr("Qui compaiono i tuoi sticker\ne quelli passati nelle chat.") } else { tr("Nessuno sticker.") }.into());
            f.elenco = v.iter().map(|x| (n(x, "id"), t(x, "percorso").to_string())).collect();
            s.set_sticker_elenco(ModelRc::new(VecModel::from_iter(v.iter().map(|x| VoceSticker { emoji: t(x, "emoji").into(), foto: Default::default() }))));
        });
    }

    fn svuota_elenco(&mut self, ui: &Principale) {
        self.elenco_giro += 1;
        self.elenco.clear();
        self.elenco_visto.clear();
        let s = ui.global::<Stato>();
        s.set_sticker_elenco(ModelRc::default());
        s.set_sticker_detto("".into());
    }

    /// Quelli che si vedono: si scaricano se serve, e se ne mostra il primo quadro. In molti fili: quelli da richiedere al telefono partono cosi' in una richiesta sola.
    fn sticker_righe(&mut self, ui: &Principale, da: usize, a: usize) {
        let nuovi: Vec<(usize, i64, String)> = (da..a.min(self.elenco.len())).filter(|i| self.elenco_visto.insert(*i)).map(|i| (i, self.elenco[i].0, self.elenco[i].1.clone())).collect();
        let (giro, lato) = (self.elenco_giro, (LATO_STICKER.1 * ui.window().scale_factor()) as u32);
        let coda = Arc::new(std::sync::Mutex::new(nuovi.into_iter()));
        for _ in 0..coda.lock().map_or(0, |c| c.len().min(16)) {
            let coda = coda.clone();
            std::thread::spawn(move || loop {
                let Some((i, id, p)) = coda.lock().ok().and_then(|mut c| c.next()) else { return };
                let p = if p.is_empty() { canale::dalla_finestra("/file", Object::new().with("file_id", id)).map(|o| t(&o, "percorso").to_string()).unwrap_or_default() } else { p };
                let Some((q, _)) = std::fs::read(p).ok().and_then(|d| sticker::Sticker::apri(d, lato)?.prossimo()) else { continue };
                let q = Pixel::clone_from_slice(q.as_raw(), q.width(), q.height());
                let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                    if f.elenco_giro != giro { return }
                    let m = ui.global::<Stato>().get_sticker_elenco();
                    if let Some(v) = m.row_data(i) { m.set_row_data(i, VoceSticker { foto: slint::Image::from_rgba8(q), ..v }) }
                }); });
            });
        }
    }

    fn sticker_manda(&mut self, ui: &Principale, i: usize) {
        let Some((id, _)) = self.elenco.get(i).cloned() else { return };
        if self.occupata(ui) { return }
        let p = self.qui().with("sticker", id);
        let p = if let Sopra::Rispondi(a) = self.sopra { self.metti_sopra(ui, Sopra::Niente); p.with("risponde_a", a) } else { p };
        self.in_fondo(ui);
        self.comando("messaggi.invia", p);
    }

    /// Le immagini dei messaggi che non sono piu' nella finestra escono dalla memoria: una pesa anche un megabyte.
    fn lascia_foto(&mut self, a: &Object) {
        let servono: std::collections::HashSet<String> = lista(a, "messaggi").iter().flat_map(|m| [format!("640:{}", t(m, "percorso")), format!("640:{}", t(m, "miniatura")), format!("mini:{}", n(m, "id"))]).collect();
        self.foto.retain(|k, _| k.starts_with("72:") || servono.contains(k));
        let ci_sono: std::collections::HashSet<i64> = lista(a, "messaggi").iter().map(|m| n(m, "id")).collect();
        let quadri = self.quadri.clone();
        self.figure.retain(|id, f| {
            let resta = ci_sono.contains(id);
            if !resta { ferma_moto(&mut f.moto); quadri.set_row_data(f.posto, Default::default()) }
            resta
        });
    }

    /// Si e' quasi in cima a cio' che si tiene: arrivano i messaggi prima, e cio' che si legge non si muove.
    fn piu_vecchi(&mut self, ui: &Principale) {
        let Some(primo) = self.messaggi.first().map(|m| m.id.clone()) else { return };
        if self.giro.perno == 0 && self.giro.quanti < FINESTRA { self.giro.quanti += PAGINA } else { self.giro.perno = primo.parse().unwrap_or(0); self.giro.quanti = FINESTRA }
        ui.global::<Stato>().set_ancora(primo);
        self.sveglia();
    }

    /// Scendendo, lo stesso dall'altra parte; arrivati in fondo si torna a seguire gli ultimi.
    fn piu_nuovi(&mut self, ui: &Principale) {
        let s = ui.global::<Stato>();
        let Some(ultimo) = self.messaggi.last().map(|m| m.id.clone()).filter(|_| self.giro.perno != 0) else { return s.set_chiesti(false) };
        self.giro.perno = if s.get_fondo() { 0 } else { ultimo.parse().unwrap_or(0) };
        s.set_ancora(ultimo);
        self.sveglia();
    }

    /// Agli ultimi messaggi, da dovunque si stesse leggendo.
    fn in_fondo(&mut self, ui: &Principale) {
        if self.giro.perno != 0 { (self.giro.perno, self.giro.quanti) = (0, PAGINA); self.sveglia() }
        self.vai = 0;
        let s = ui.global::<Stato>();
        s.set_ancora("".into());
        s.set_giu(s.get_giu() + 1);
    }

    /// Quali reazioni mostrare nel menu di questo messaggio: decide il servizio.
    fn reazioni(&mut self, ui: &Principale, id: SharedString) {
        let s = ui.global::<Stato>();
        s.set_reazioni(ModelRc::default());
        s.set_reazioni_perche("".into());
        let p = Object::new().with("chat", id_chat(self.giro.chat)).with("messaggio", id.parse::<i64>().unwrap_or(0));
        let corpo = Object::new().with("id", "messaggi.reazioni").with("params", p).with("finestra", true);
        std::thread::spawn(move || {
            let r = canale::dalla_finestra("/commands", corpo);
            let _ = slint::invoke_from_event_loop(move || { con(|_, ui| {
                let s = ui.global::<Stato>();
                if s.get_menu_messaggio().id != id { return }
                let vuoto = Object::new();
                let o = r.as_ref().ok().filter(|o| b(o, "ok")).and_then(|o| lista(o, "results").first()?.get("data")?.as_object()).unwrap_or(&vuoto);
                // i segni vecchi, come il cuore, senza questa coda si disegnano in bianco e nero
                let v: Vec<SharedString> = o.get("reazioni").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_str).take(6).map(|e| if e.chars().count() == 1 && e < "\u{1f000}" { format!("{e}\u{fe0f}").into() } else { e.into() }).collect();
                s.set_reazioni_perche(if !v.is_empty() { "".into() } else if t(o, "perche").is_empty() { tr("Le reazioni ora non rispondono").into() } else { t(o, "perche").into() });
                s.set_reazioni(ModelRc::new(VecModel::from(v)));
            }); });
        });
    }

    fn mostra_fissato(&self, ui: &Principale) {
        let s = ui.global::<Stato>();
        s.set_fissato(self.fissati.get(self.fissato).map_or("".into(), |f| f.1.as_str().into()));
        s.set_fissato_conto(if self.fissati.len() > 1 { trf!("{} di {}", self.fissato + 1, self.fissati.len()).into() } else { "".into() });
    }

    /// Porta la chat al messaggio della striscia, che poi mostra il successivo.
    fn vai_al_fissato(&mut self, ui: &Principale) {
        let Some((id, _)) = self.fissati.get(self.fissato) else { return };
        self.vai = *id;
        self.fissato = (self.fissato + 1) % self.fissati.len();
        self.mostra_fissato(ui);
        self.raggiungi(ui);
    }

    /// Se il messaggio non e' fra quelli che si tengono, si va a leggere attorno a lui: conta poco quanto e' vecchio.
    fn raggiungi(&mut self, ui: &Principale) {
        if self.vai == 0 { return }
        let (s, id) = (ui.global::<Stato>(), SharedString::from(self.vai.to_string()));
        if self.messaggi.iter().any(|m| m.id == id) {
            self.vai = 0;
            s.set_vai("".into());
            s.set_vai_fatto(false);
            s.set_ancora(id.clone());
            arriva(self.ui.clone(), id, s.get_aperta(), 40);
        } else if self.giro.perno != self.vai { (self.giro.perno, self.giro.quanti) = (self.vai, FINESTRA); self.sveglia() }
        else { self.vai = 0; self.dice(ui, tr("Quel messaggio non c'è più.")) }
    }

    /// Letta e' la chat che la persona ha davanti: finestra in primo piano, e la vista sulla chat.
    fn segna_letti(&mut self, a: &Object) {
        // gli avvisi di Telegram contano fra i non letti anche quando li ha causati la persona
        let ids: Vec<i64> = lista(a, "messaggi").iter().filter(|m| !b(m, "mio") || t(m, "tipo") == "servizio").map(|m| n(m, "id")).collect();
        let ultimo = ids.iter().copied().max().unwrap_or(0);
        if n(a, "non_letti") == 0 || ultimo == 0 || ultimo == self.letti || !guarda(&self.ui) { return }
        self.letti = ultimo;
        #[cfg(target_os = "macos")]
        sistema::togli_avviso(self.giro.chat, self.giro.argomento);
        let ids: Vec<Value> = ids.into_iter().map(Value::from).collect();
        let corpo = Object::new().with("chat", self.giro.chat).with("argomento", self.giro.argomento).with("messaggi", ids);
        std::thread::spawn(move || { let _ = canale::dalla_finestra("/letti", corpo); });
    }

    /// Un comando al motore, lo stesso del terminale; se rifiuta lo si legge in basso.
    fn comando(&mut self, id: &'static str, params: Object) { self.comando_e_poi(id, params, |_, _, _| {}) }

    fn comando_e_poi(&mut self, id: &'static str, params: Object, poi: impl FnOnce(&mut Finestra, &Principale, Result<&Object, ()>) + Send + 'static) {
        let corpo = Object::new().with("id", id).with("params", params).with("finestra", true);
        std::thread::spawn(move || {
            let r = canale::dalla_finestra("/commands", corpo);
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                match &r {
                    Ok(o) if b(o, "ok") => { let d = lista(o, "results").first().and_then(|x| x.get("data")).and_then(Value::as_object).cloned().unwrap_or_default(); poi(f, ui, Ok(&d)) }
                    altro => {
                        let detto = altro.as_ref().map_or(tr("il motore non risponde"), |o| t(o, "error"));
                        f.dice(ui, detto.strip_prefix(&format!("{id}: ")).unwrap_or(detto));
                        poi(f, ui, Err(()))
                    }
                }
                f.sveglia();
            }); });
        });
    }

    /// La chat aperta, e il suo argomento, come parametri di un comando.
    fn qui(&self) -> Object {
        let o = Object::new().with("chat", id_chat(self.giro.chat));
        if self.giro.argomento == 0 { o } else { o.with("argomento", self.giro.argomento) }
    }

    /// La casella cambia chat: cio' che la persona ha scritto diventa la bozza di quella che lascia.
    fn salva_bozza(&mut self, ui: &Principale) {
        let scritto = ui.global::<Stato>().get_bozza();
        if self.giro.chat == 0 || matches!(self.sopra, Sopra::Modifica(_)) || scritto == self.bozza_nota.as_str() { return }
        self.bozza_nota = scritto.to_string();
        self.comando("messaggi.bozza", self.qui().with("testo", scritto.as_str()));
    }

    /// Cambia cio' che elenca la barra.
    fn vai(&mut self, ui: &Principale, dove: Luogo) {
        if let Luogo::Gruppo(_) = dove { if !matches!(self.luogo, Luogo::Gruppo(_)) { self.prima = self.luogo } }
        self.luogo = dove;
        self.giro.gruppo = if let Luogo::Gruppo(g) = dove { g } else { 0 };
        ui.global::<Stato>().set_cercato("".into());
        ui.global::<Stato>().set_cerca_modi(false);
        ui.global::<Stato>().set_cerca_modo(0);
        ui.global::<Stato>().set_cerca_detto("".into());
        self.cerca_giro += 1;
        self.disegna(ui);
        self.sveglia();
    }

    /// Oltre alle chat, la rubrica: si guarda quando la persona smette di scrivere. Su Telegram si puo' cercare invece in tutta Telegram,
    /// e allora si vede solo quello, e si chiede solo col tasto o con Invio.
    fn cerca(&mut self, ui: &Principale, come: Cerca) {
        let s = ui.global::<Stato>();
        let testo = s.get_cercato().trim().to_string();
        let telegram = s.get_servizio() == 1;
        let niente = testo.is_empty() || !s.get_passo().is_empty() || matches!(self.luogo, Luogo::Gruppo(_));
        match come { Cerca::In(q) => s.set_cerca_modo(q), _ if niente || !telegram => s.set_cerca_modo(0), _ => {} }
        let fuori = s.get_cerca_modo() == 1;
        if matches!(come, Cerca::Invio) && !fuori { return }
        self.cerca_giro += 1;
        s.set_cerca_modi(telegram && !niente);
        let manca = if !fuori || the_chat::comandi::numero_di(&testo).is_some() { "" }
            else if testo.chars().all(|c| !c.is_alphabetic()) { tr("Numero col prefisso, come +39") }
            else if testo.chars().count() < 3 { tr("Almeno 3 lettere") }
            else if matches!(come, Cerca::Scritto) { tr("Premi Invio per cercare") } else { "" };
        let aspetta = !manca.is_empty() || (fuori && matches!(come, Cerca::Scritto));
        s.set_cerca_detto(if !manca.is_empty() { manca } else if aspetta { tr("Premi Invio per cercare") } else if fuori { tr("Un momento…") } else { "" }.into());
        if niente || fuori || matches!(come, Cerca::In(_)) { self.trovati.clear() }
        self.disegna(ui);
        if niente || aspetta { return }
        let giro = self.cerca_giro;
        let p = Object::new().with("testo", testo).with("servizio", if telegram { "telegram" } else { "whatsapp" }).with("fuori", fuori);
        slint::Timer::single_shot(Duration::from_millis(if matches!(come, Cerca::Scritto) { 300 } else { 0 }), move || {
            if con(|f, _| f.cerca_giro == giro) != Some(true) { return }
            std::thread::spawn(move || {
                let r = canale::dalla_finestra("/commands", Object::new().with("id", "contatti.cerca").with("params", p).with("finestra", true).with("limit", 100i64));
                let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                    if f.cerca_giro != giro { return }
                    f.trovati = r.as_ref().ok().filter(|o| b(o, "ok")).and_then(|o| Some(lista(lista(o, "results").first()?, "data").into_iter().cloned().collect())).unwrap_or_default();
                    f.disegna(ui);
                    let nessuno = f.trovati.is_empty() && f.voci.is_empty();
                    let detto = match &r {
                        Ok(o) if !b(o, "ok") => t(o, "error").trim_start_matches("contatti.cerca: "),
                        Err(_) => tr("Il motore non risponde"),
                        _ if nessuno && fuori => tr("Nessuno su Telegram"),
                        _ if nessuno && telegram => tr("Nessuno in rubrica"),
                        _ => "",
                    };
                    ui.global::<Stato>().set_cerca_detto(detto.into());
                }); });
            });
        });
    }

    // ---- un sondaggio nuovo ----
    fn sondaggio_apri(&mut self, ui: &Principale) {
        let s = ui.global::<Stato>();
        self.nuovo = (String::new(), vec![String::new(); 2]);
        self.nuove_scelte.set_vec(vec![SharedString::new(); 2]);
        s.set_sondaggio_scelte(ModelRc::from(self.nuove_scelte.clone()));
        s.set_sondaggio_pronto(false);
        s.set_sondaggio_piu(false);
        s.set_sondaggio_anonimo(true);
        s.set_avviso("".into());
        s.set_sondaggio_aperto(true);
    }

    fn sondaggio_scritto(&mut self, ui: &Principale, quale: Option<usize>, testo: &str) {
        match quale { None => self.nuovo.0 = testo.into(), Some(i) => if let Some(x) = self.nuovo.1.get_mut(i) { *x = testo.into() } }
        if self.nuovo.1.len() < 12 && self.nuovo.1.iter().all(|x| !x.trim().is_empty()) { self.nuovo.1.push(String::new()); self.nuove_scelte.push(SharedString::new()) }
        ui.global::<Stato>().set_sondaggio_pronto(!self.nuovo.0.trim().is_empty() && self.nuovo.1.iter().filter(|x| !x.trim().is_empty()).count() > 1);
    }

    fn sondaggio_crea(&mut self, ui: &Principale) {
        let s = ui.global::<Stato>();
        s.set_sondaggio_pronto(false);   // un clic solo
        let p = Object::new().with("chat", id_chat(self.giro.chat)).with("domanda", self.nuovo.0.trim()).with("scelte", self.nuovo.1.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect::<Vec<_>>()).with("piu", s.get_sondaggio_piu());
        let p = if s.get_sondaggi() == "anonimo" { p.with("anonimo", s.get_sondaggio_anonimo()) } else { p };
        let p = if self.giro.argomento != 0 { p.with("argomento", self.giro.argomento) } else { p };
        self.comando_e_poi("messaggi.sondaggio", p, |_, ui, r| { let s = ui.global::<Stato>(); if r.is_ok() { s.set_sondaggio_aperto(false) } else { s.set_sondaggio_pronto(true) } });
    }

    /// Una voce dell'elenco: un gruppo diviso in argomenti si apre nella barra, il resto a destra.
    fn scegli(&mut self, ui: &Principale, chat: i64, argomento: i64) {
        let forum = argomento == 0 && lista(&self.vista, "chat").iter().any(|c| n(c, "chat") == chat && b(c, "forum"));
        if forum { self.vai(ui, Luogo::Gruppo(chat)) } else { self.apri(ui, chat, argomento) }
    }

    fn apri(&mut self, ui: &Principale, chat: i64, argomento: i64) {
        if (chat, argomento) == (self.giro.chat, self.giro.argomento) || chat == 0 || self.occupata(ui) { return }
        self.salva_bozza(ui);
        self.ferma_audio(ui);
        self.metti_sopra(ui, Sopra::Niente);
        self.ferma(ui);
        self.chiudi_visore(ui);
        self.attesi.clear();
        self.scheda = None;
        self.giro = Giro { chat, argomento, quanti: PAGINA, perno: 0, subito: true, ..self.giro };
        self.letti = 0;
        self.vai = 0;
        self.guasti = 0;
        ui.global::<Stato>().set_ancora("".into());
        self.sveglia();
    }

    /// Il clic su un avviso, o una chat chiesta dal terminale.
    fn apri_da_fuori(&mut self, ui: &Principale, chat: i64, argomento: i64) {
        if self.registra.is_some() && self.giro.chat != chat { return }
        let s = ui.global::<Stato>();
        s.set_vista("chat".into());
        s.set_servizio(servizio_di(chat) as i32);
        self.luogo = Luogo::Chat;
        self.apri(ui, chat, argomento);
        if argomento != 0 { self.vai(ui, Luogo::Gruppo(chat)) }
    }

    /// Nessuna chat aperta: si e' passati all'altro servizio.
    fn lascia(&mut self, ui: &Principale) {
        if let Some(r) = &self.registra { let _ = r.send(microfono::Fine::Butta); }
        self.salva_bozza(ui);
        self.ferma_audio(ui);
        self.metti_sopra(ui, Sopra::Niente);
        self.ferma(ui);
        self.chiudi_visore(ui);
        self.attesi.clear();
        self.scheda = None;
        self.giro = Giro { chat: 0, argomento: 0, subito: true, ..self.giro };
        self.bozza_nota.clear();
        let s = ui.global::<Stato>();
        s.set_bozza("".into());
        s.set_aperta("".into());
        s.set_aperta_gruppo("".into());
    }

    fn metti_sopra(&mut self, ui: &Principale, sopra: Sopra) {
        let s = ui.global::<Stato>();
        let breve = |id: i64| self.messaggi.iter().find(|m| m.id == id.to_string().as_str()).map(|m| m.testo.replace('\n', " ")).unwrap_or_default();
        let prima = self.sopra.file().map(str::to_owned);
        if prima.as_deref() != sopra.file() { s.set_sopra_ha_foto(false) }
        if let Some(f) = sopra.file().filter(|f| prima.as_deref() != Some(*f)) {
            // l'anteprima di una foto da mandare
            let f = f.to_owned();
            std::thread::spawn(move || if let Some(p) = rimpicciolita(Path::new(&f), 240) {
                let _ = slint::invoke_from_event_loop(move || { con(|x, ui| if x.sopra.file() == Some(&f) { let s = ui.global::<Stato>(); s.set_sopra_foto(slint::Image::from_rgba8(p)); s.set_sopra_ha_foto(true) }); });
            });
        }
        s.set_sopra_modifica(matches!(sopra, Sopra::Modifica(_)));
        s.set_sopra_due(matches!(sopra, Sopra::File(_, Some(_))));
        s.set_sopra_casella(match &sopra {
            Sopra::Niente => String::new(),
            Sopra::Rispondi(id) => trf!("Rispondi a: {}", breve(*id)),
            Sopra::Modifica(id) => trf!("Modifica: {}", breve(*id)),
            Sopra::File(f, a) => a.map_or(String::new(), |a| trf!("Rispondi a: {}", breve(a)) + "\n") + &trf!("Allegato: {} · {}", if incollata(f) { tr("immagine incollata").into() } else { Path::new(f).file_name().unwrap_or_default().to_string_lossy() }, quanto_pesa(std::fs::metadata(f).map_or(0, |m| m.len() as i64))),
        }.into());
        if matches!(self.sopra, Sopra::Modifica(_)) && !matches!(sopra, Sopra::Modifica(_)) { s.set_bozza(self.bozza_nota.as_str().into()) }
        self.sopra = sopra;
        // un'immagine incollata e poi tolta non serve piu'
        if let Some(f) = prima.filter(|f| self.sopra.file() != Some(f) && incollata(f)) { let _ = std::fs::remove_file(f); }
    }

    /// Chi stava rispondendo risponde con il file.
    fn allega(&mut self, ui: &Principale, file: String) { self.metti_sopra(ui, Sopra::File(file, self.sopra.risposta())) }

    /// Ctrl+V nella casella: un'immagine o un file copiati diventano l'allegato. Falso se tocca alla casella.
    fn incolla(&mut self, ui: &Principale) -> bool {
        let cosa = sistema::copiato();
        if self.giro.chat == 0 || matches!(cosa, Copiato::Altro) { return false }
        if matches!(self.sopra, Sopra::Modifica(_)) { self.dice(ui, tr("Prima finisci la modifica.")); return true }
        let file = match cosa {
            Copiato::File(v) => {
                let Some(f) = v.iter().find(|f| Path::new(f).is_file()) else { self.dice(ui, tr("Le cartelle non si possono inviare.")); return true };
                if v.len() > 1 { self.dice(ui, tr("Un file alla volta: ho preso il primo.")) }
                Some(f.clone())
            }
            Copiato::Png(b) => salva_incollata(None, b),
            Copiato::Immagine(i) => in_png(&i).and_then(|b| salva_incollata(Some(i), b)),
            Copiato::Altro => None,
        };
        match file { Some(f) => self.allega(ui, f), None => self.dice(ui, tr("L'immagine copiata non si riesce a leggere.")) }
        true
    }

    fn invia(&mut self, ui: &Principale, testo: &str) {
        let testo = testo.trim().to_string();
        if self.giro.chat == 0 || (testo.is_empty() && self.sopra.file().is_none()) { return }
        let p = self.qui().with("testo", testo.as_str());
        let (id, p) = match std::mem::replace(&mut self.sopra, Sopra::Niente) {
            Sopra::Niente => ("messaggi.invia", p),
            Sopra::Rispondi(a) => ("messaggi.invia", p.with("risponde_a", a)),
            Sopra::Modifica(m) => ("messaggi.modifica", p.with("messaggio", m)),
            Sopra::File(f, a) => { let p = p.with("file", f); ("messaggi.invia", if let Some(a) = a { p.with("risponde_a", a) } else { p }) }
        };
        let (s, chat) = (ui.global::<Stato>(), (self.giro.chat, self.giro.argomento));
        s.set_sopra_casella("".into());
        s.set_sopra_ha_foto(false);
        s.set_bozza("".into());
        self.bozza_nota.clear();
        self.in_fondo(ui);
        self.comando_e_poi(id, p, move |f, ui, r| {
            // rifiutato: il testo torna nella casella, se nel frattempo non ce n'e' un altro
            let s = ui.global::<Stato>();
            if r.is_err() && (f.giro.chat, f.giro.argomento) == chat && s.get_bozza().is_empty() { s.set_bozza(testo.as_str().into()) }
        });
    }

    /// Le chat a cui si puo' inoltrare: quelle dello stesso servizio, anche archiviate.
    fn a_chi(&mut self, cerca: &str) -> Vec<VoceChat> {
        let (cerca, quale) = (cerca.trim().to_lowercase(), servizio_di(self.giro.chat));
        let v: Vec<(i64, String, String)> = lista(&self.vista, "chat").into_iter().filter(|c| servizio_di(n(c, "chat")) == quale && t(c, "nome").to_lowercase().contains(&cerca))
            .map(|c| (n(c, "chat"), t(c, "nome").to_string(), t(c, "foto").to_string())).collect();
        v.into_iter().map(|(id, nome, foto)| {
            let (ha_foto, foto) = self.foto(&foto, 72);
            VoceChat { id: id.to_string().into(), iniziali: iniziali(&nome), nome: nome.into(), ha_foto, foto, ..Default::default() }
        }).collect()
    }

    fn su_messaggio(&mut self, ui: &Principale, id: i64, cosa: &str) {
        let p = || Object::new().with("chat", id_chat(self.giro.chat)).with("messaggio", id);
        match cosa {
            "rispondi" => { let nuova = match self.sopra.file() { Some(f) => Sopra::File(f.to_owned(), Some(id)), None => Sopra::Rispondi(id) }; self.metti_sopra(ui, nuova) }
            "modifica" => {
                let testo = self.messaggi.iter().find(|m| m.id == id.to_string().as_str()).map(|m| m.testo.clone()).unwrap_or_default();
                self.salva_bozza(ui);
                self.metti_sopra(ui, Sopra::Modifica(id));
                ui.global::<Stato>().set_bozza(testo);
            }
            "fissa" | "non-fissare" => self.comando("messaggi.fissa", p().with("fissato", cosa == "fissa")),
            "elimina" => self.comando("messaggi.elimina", p()),
            "elimina-per-tutti" => self.comando("messaggi.elimina", p().with("per_tutti", true)),
            // il clic: una foto si allarga, una gif gira, un file arriva e si apre
            "apri" => match self.file_di(id) {
                Some((f, _)) if IN_GRANDE.contains(&t(&f, "tipo")) => self.allarga(ui, id),
                Some((f, Some(_))) if !b(&f, "mio") && t(&f, "percorso").is_empty() => self.smetti(id),
                Some((f, _)) if ["vocale", "audio"].contains(&t(&f, "tipo")) => match &self.audio { Some((q, v, _)) if *q == id => { let _ = v.send(filmato::Ordine::Pausa); } _ => self.con_il_file(ui, id, Fine::Ascolta) },
                Some((f, _)) if t(&f, "tipo") == "gif" => if self.gira.as_ref().is_some_and(|g| g.0 == id) { self.ferma(ui) } else { self.con_il_file(ui, id, Fine::Suona) },
                Some((f, _)) if t(&f, "tipo") == "sticker" => if t(&f, "percorso").is_empty() { scarica(n(&f, "file_id"), false) } else { self.muovi(ui, id) },
                Some(_) => self.con_il_file(ui, id, Fine::Apri),
                None => {}
            },
            "apri-fuori" => self.con_il_file(ui, id, Fine::Apri),
            "cartella" => self.con_il_file(ui, id, Fine::Cartella),
            "salva" => self.con_il_file(ui, id, Fine::Salva),
            "togli-reazione" => {
                let mia = lista(self.vista.get("aperta").and_then(Value::as_object).unwrap_or(&Object::new()), "messaggi").iter().find(|m| n(m, "id") == id)
                    .and_then(|m| m.get("reazioni")?.as_list()?.iter().filter_map(Value::as_str).find(|r| r.ends_with(')'))?.split(' ').next().map(str::to_string));
                if let Some(e) = mia { self.comando("messaggi.reagisci", p().with("reazione", e).with("togli", true)) }
            }
            "ritira" => self.vota(id, Vec::new()),
            "vota" => if let Some((_, quali)) = self.scheda.clone().filter(|s| s.0 == id) { self.vota(id, quali) },
            altro => if let Some(i) = altro.strip_prefix("scegli ") { self.scegli_voto(ui, id, i.parse().unwrap_or(0)) } else if let Some(e) = altro.strip_prefix("reagisci ") { self.comando("messaggi.reagisci", p().with("reazione", e.trim_end_matches('\u{fe0f}'))) },
        }
    }
}

impl Finestra {
    /// Il messaggio con un file, e a che punto e' se sta scendendo.
    fn file_di(&self, id: i64) -> Option<(Object, Option<i64>)> {
        let m = lista(self.vista.get("aperta")?.as_object()?, "messaggi").into_iter().find(|m| n(m, "id") == id && n(m, "file_id") != 0)?;
        Some((m.clone(), m.get("percento").and_then(Value::as_integer)))
    }

    fn smetti(&mut self, id: i64) {
        self.attesi.retain(|a| a.id != id);
        if let Some((m, _)) = self.file_di(id) { scarica(n(&m, "file_id"), true) }
        self.sveglia();
    }

    /// Se il file c'e' lo usa; altrimenti lo chiede, e lo usa quando arriva.
    fn con_il_file(&mut self, ui: &Principale, id: i64, fine: Fine) {
        let Some((m, _)) = self.file_di(id) else { return };
        let p = PathBuf::from(t(&m, "percorso"));
        if !p.is_file() {
            self.attesi.retain(|a| a.id != id);
            self.attesi.push(Atteso { id, fine, giro: n(&m, "guasto_giro"), visto: false });
            scarica(n(&m, "file_id"), false);
            return self.sveglia();
        }
        match fine {
            Fine::Suona => self.suona(ui, id, p),
            Fine::Ascolta => self.ascolta(ui, id, p),
            Fine::Allarga => if self.visore == id { self.nel_visore(ui, id, t(&m, "tipo") != "foto", p) },
            Fine::Apri => { std::thread::spawn(move || sistema::apri_file(&p)); }
            Fine::Cartella => { std::thread::spawn(move || { sistema::da_internet(&p); sistema::mostra_nella_cartella(&p) }); }
            Fine::Salva => {
                let nome = t(&m, "file").to_string();
                std::thread::spawn(move || {
                    let Some(dove) = sistema::scegli_dove(&nome) else { return };
                    sistema::da_internet(&p);
                    if std::fs::copy(&p, dove).is_err() { avverti(tr("Il file non si è potuto salvare lì.")) }
                });
            }
        }
    }

    /// I file chiesti che sono arrivati.
    fn arrivati(&mut self, ui: &Principale) {
        for a in std::mem::take(&mut self.attesi) {
            let Some((m, percento)) = self.file_di(a.id) else { self.attesi.push(a); continue };
            if Path::new(t(&m, "percorso")).is_file() { self.con_il_file(ui, a.id, a.fine); continue }
            // si e' fermato senza arrivare: lo si dice, invece di aspettare per sempre
            if percento.is_none() && (a.visto || n(&m, "guasto_giro") != a.giro) {
                if a.fine == Fine::Allarga && self.visore == a.id { self.chiudi_visore(ui) }
                let g = t(&m, "guasto");
                self.dice(ui, &if g.is_empty() { tr("Il file non si riesce a scaricare. Riprova più tardi.").to_string() } else { maiuscola(g) });
                continue;
            }
            self.attesi.push(Atteso { visto: a.visto || percento.is_some(), ..a });
        }
    }

    fn ferma(&mut self, ui: &Principale) {
        if let Some((_, segno)) = self.gira.take() { segno.store(true, Ordering::Relaxed) }
        let s = ui.global::<Stato>();
        s.set_gira("".into());
        s.set_quadro(Default::default());
    }

    /// Una gif alla volta. Senza la finestra davanti il disegno si ferma.
    fn suona(&mut self, ui: &Principale, id: i64, p: PathBuf) {
        self.ferma(ui);
        let segno = Arc::new(AtomicBool::new(false));
        self.gira = Some((id, segno.clone()));
        let lato = (320.0 * ui.window().scale_factor()) as u32;
        std::thread::spawn(move || {
            let libero = Arc::new(AtomicBool::new(true));
            let bene = filmato::suona(&p, lato, &segno.clone(), |q| {
                // se la finestra non ha ancora disegnato il quadro di prima, questo si salta
                if !libero.swap(false, Ordering::Relaxed) { return }
                let (libero, segno) = (libero.clone(), segno.clone());
                let q = Pixel::clone_from_slice(q.as_raw(), q.width(), q.height());
                let _ = slint::invoke_from_event_loop(move || {
                    libero.store(true, Ordering::Relaxed);
                    if segno.load(Ordering::Relaxed) { return }
                    con(|f, ui| if guarda(&f.ui) || prove::in_prova() { let s = ui.global::<Stato>(); s.set_quadro(slint::Image::from_rgba8(q)); s.set_gira(id.to_string().into()) });
                });
            });
            // un formato che il sistema non sa leggere: si apre fuori
            if !bene { let _ = slint::invoke_from_event_loop(move || { con(|f, ui| { f.ferma(ui); f.con_il_file(ui, id, Fine::Apri) }); }); }
        });
    }

    // ---- i vocali e gli audio ----
    /// Uno alla volta. Un vocale prima si svolge in un WAV, che Windows sa sempre suonare; finito, si toglie.
    fn ascolta(&mut self, ui: &Principale, id: i64, p: PathBuf) {
        self.ferma_audio(ui);
        if self.registra.is_some() { return }
        let (manda, ordini) = mpsc::channel();
        self.ascolti += 1;
        let questo = self.ascolti;
        self.audio = Some((id, manda.clone(), questo));
        let s = ui.global::<Stato>();
        s.set_suona(id.to_string().into());
        s.set_suona_corre(true);
        if self.file_di(id).is_some_and(|(m, _)| t(&m, "tipo") == "vocale" && !b(&m, "mio")) {
            let corpo = Object::new().with("chat", self.giro.chat).with("messaggio", id);
            std::thread::spawn(move || { let _ = canale::dalla_finestra("/ascoltato", corpo); });
        }
        let (veloce, muto) = (s.get_suona_veloce() as f64, prove::in_prova());   // una prova non fa rumore
        std::thread::spawn(move || {
            let wav = file_nuovo("ascolto", "wav");
            let _ = std::fs::create_dir_all(wav.parent().unwrap());
            let svolto = vocale::in_wav(&p, &wav);
            let bene = filmato::audio(if svolto { &wav } else { &p }, veloce, muto, (manda, ordini), |punto| {
                let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                    if f.audio.as_ref().is_none_or(|a| a.2 != questo) { return }
                    let s = ui.global::<Stato>();
                    s.set_suona_corre(punto.corre);
                    s.set_suona_punto(if punto.durata > 0.0 { (punto.tempo / punto.durata) as f32 } else { 0.0 });
                    s.set_suona_tempo(format!("{} / {}", minuti(punto.tempo), minuti(punto.durata)).into());
                }); });
            });
            let _ = std::fs::remove_file(&wav);
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                if !f.audio.as_ref().is_some_and(|a| a.2 == questo) { return }
                f.ferma_audio(ui);
                if !bene { f.dice(ui, &trf!("{} non sa leggere questo audio qui dentro: lo apro fuori.", sistema!())); f.con_il_file(ui, id, Fine::Apri) }
            }); });
        });
    }

    fn ferma_audio(&mut self, ui: &Principale) {
        if let Some((_, v, _)) = self.audio.take() { let _ = v.send(filmato::Ordine::Ferma); }
        self.attesi.retain(|a| a.fine != Fine::Ascolta);
        let s = ui.global::<Stato>();
        s.set_suona("".into());
        s.set_suona_corre(false);
        s.set_suona_punto(0.0);
        s.set_suona_tempo("".into());
    }

    fn registra(&mut self, ui: &Principale) {
        if self.registra.is_some() || self.giro.chat == 0 { return }
        self.ferma_audio(ui);
        let (manda, ordini) = mpsc::channel();
        self.registra = Some(manda);
        let s = ui.global::<Stato>();
        s.set_registra_tempo(minuti(0.0).into());
        s.set_registra_forte(0.0);
        s.set_registra(true);
        std::thread::spawn(move || {
            let p = file_nuovo("vocale", "ogg");
            let mut detto = std::time::Instant::now();
            let esito = microfono::registra(&p, &ordini, |secondi, forte| {
                if detto.elapsed() < Duration::from_millis(90) { return }
                detto = std::time::Instant::now();
                let _ = slint::invoke_from_event_loop(move || { con(|_, ui| { let s = ui.global::<Stato>(); s.set_registra_tempo(minuti(secondi).into()); s.set_registra_forte(forte) }); });
            });
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                f.registra = None;
                ui.global::<Stato>().set_registra(false);
                match esito { Ok(true) => f.manda_vocale(ui, p), Ok(false) => {} Err(e) => f.dice(ui, &e) }
            }); });
        });
    }

    fn manda_vocale(&mut self, ui: &Principale, p: PathBuf) {
        let corpo = self.qui().with("file", p.display().to_string()).with("vocale", true);
        let corpo = if let Sopra::Rispondi(a) = self.sopra { self.metti_sopra(ui, Sopra::Niente); corpo.with("risponde_a", a) } else { corpo };
        self.in_fondo(ui);
        self.comando_e_poi("messaggi.invia", corpo, move |_, _, r| if r.is_err() { let _ = std::fs::remove_file(&p); });
    }

    /// Si sta registrando per questa chat: prima si manda o si annulla.
    fn occupata(&mut self, ui: &Principale) -> bool {
        let si = self.registra.is_some();
        if si { self.dice(ui, tr("Stai registrando un vocale: prima invialo o annullalo.")) }
        si
    }

    // ---- la foto grande ----
    fn allarga(&mut self, ui: &Principale, id: i64) {
        let Some((m, _)) = self.file_di(id) else { return };
        let foto = t(&m, "tipo") == "foto";
        self.ferma(ui);
        self.ferma_video(ui);
        if !foto { self.ferma_audio(ui) }
        self.attesi.retain(|a| a.fine != Fine::Allarga);
        self.visore = id;
        let s = ui.global::<Stato>();
        // intanto che arriva si vede la sua immagine piccola
        let piccola = if foto { Default::default() } else { self.foto(t(&m, "miniatura"), 640) };
        let piccola = if piccola.0 { piccola } else { self.mini(id, t(&m, "mini")) };
        s.set_visore_foto(piccola.1);
        s.set_visore_attesa(tr("Un momento…").into());
        s.set_visore_detto(format!("{}, {}", if b(&m, "mio") { tr("Tu") } else { t(&m, "autore") }, t(&m, "ora")).into());
        s.set_visore_pronto(false);
        s.set_visore(true);
        self.con_il_file(ui, id, Fine::Allarga);
    }

    /// Il file c'e': la foto si mostra, il video parte.
    fn nel_visore(&mut self, ui: &Principale, id: i64, video: bool, p: PathBuf) {
        if video { return self.suona_video(ui, id, p) }
        std::thread::spawn(move || {
            let i = rimpicciolita(&p, 2000);
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
                if f.visore != id { return }
                match i { Some(i) => { let s = ui.global::<Stato>(); s.set_visore_foto(slint::Image::from_rgba8(i)); s.set_visore_pronto(true) } None => { f.chiudi_visore(ui); f.dice(ui, tr("Questa foto non si riesce ad aprire.")) } }
            }); });
        });
    }

    fn suona_video(&mut self, ui: &Principale, id: i64, p: PathBuf) {
        self.ferma_video(ui);
        let (manda, ordini) = mpsc::channel();
        self.video = Some(manda.clone());
        let s = ui.global::<Stato>();
        s.set_visore_video(true);
        let muto = s.get_visore_muto() || prove::in_prova();   // una prova non fa rumore
        let lato = (ui.window().size().width.max(ui.window().size().height)).min(1280);
        std::thread::spawn(move || {
            let libero = Arc::new(AtomicBool::new(true));
            let bene = filmato::video(&p, lato, muto, (manda, ordini), |q, punto| {
                // mentre corre un quadro in ritardo si salta; da fermo si mostra sempre
                let q = q.filter(|_| libero.swap(false, Ordering::Relaxed) || !punto.corre).map(|q| Pixel::clone_from_slice(q.as_raw(), q.width(), q.height()));
                let libero = libero.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if q.is_some() { libero.store(true, Ordering::Relaxed) }
                    con(|f, ui| {
                        if f.visore != id || f.video.is_none() { return }
                        let s = ui.global::<Stato>();
                        if let Some(q) = q { s.set_visore_foto(slint::Image::from_rgba8(q)); s.set_visore_pronto(true) }
                        s.set_visore_corre(punto.corre);
                        s.set_visore_punto(if punto.durata > 0.0 { (punto.tempo / punto.durata) as f32 } else { 0.0 });
                        s.set_visore_tempo(format!("{} / {}", minuti(punto.tempo), minuti(punto.durata)).into());
                    });
                });
            });
            if !bene { let _ = slint::invoke_from_event_loop(move || { con(|f, ui| if f.visore == id { f.chiudi_visore(ui); f.dice(ui, &trf!("{} non sa leggere questo video qui dentro: lo apro fuori.", sistema!())); f.con_il_file(ui, id, Fine::Apri) }); }); }
        });
    }

    fn al_video(&self, o: filmato::Ordine) { if let Some(v) = &self.video { let _ = v.send(o); } }

    fn ferma_video(&mut self, ui: &Principale) {
        if let Some(v) = self.video.take() { let _ = v.send(filmato::Ordine::Ferma); }
        let s = ui.global::<Stato>();
        s.set_visore_video(false);
        s.set_visore_corre(false);
        s.set_visore_punto(0.0);
        s.set_visore_tempo("".into());
    }

    fn chiudi_visore(&mut self, ui: &Principale) {
        self.ferma_video(ui);
        self.attesi.retain(|a| a.fine != Fine::Allarga);
        self.visore = 0;
        let s = ui.global::<Stato>();
        s.set_visore(false);
        s.set_visore_foto(Default::default());
    }

    /// La foto o il video prima (-1) o dopo (1), fra i messaggi caricati.
    fn altra_foto(&mut self, ui: &Principale, passo: i64) {
        let foto: Vec<i64> = self.vista.get("aperta").and_then(Value::as_object).map(|a| lista(a, "messaggi").iter().filter(|m| IN_GRANDE.contains(&t(m, "tipo")) && n(m, "file_id") != 0).map(|m| n(m, "id")).collect()).unwrap_or_default();
        let Some(i) = foto.iter().position(|f| *f == self.visore) else { return };
        if let Some(f) = i.checked_add_signed(passo as isize).and_then(|i| foto.get(i)) { self.allarga(ui, *f) }
    }
}

/// Cio' che un clic mostra in grande.
const IN_GRANDE: [&str; 3] = ["foto", "video", "videomessaggio"];

/// I pezzi di riga occupati dai link di un testo largo cosi'.
fn tratti(ui: &Principale, testo: &SharedString, largo: f32) -> Vec<Tratto> {
    let mut v: Vec<Tratto> = Vec::new();
    for r in link::trova(testo) {
        let quale: SharedString = testo[r.clone()].into();
        let posti: Vec<usize> = testo[r.clone()].char_indices().map(|(i, _)| r.start + i).chain([r.end]).collect();
        // su una riga sola si legge quanto e' largo ogni carattere; andando a capo, dove sta
        let dritti: Vec<f32> = posti.iter().map(|i| ui.invoke_righello(testo.clone(), 100_000.0, *i as i32).x).collect();
        let mut riga: Option<Tratto> = None;
        for (i, posto) in posti[..posti.len() - 1].iter().enumerate() {
            let p = ui.invoke_righello(testo.clone(), largo, *posto as i32);
            let fine = p.x + (dritti[i + 1] - dritti[i]).max(0.0);
            match &mut riga {
                Some(t) if (t.y - p.y).abs() < 4.0 => t.largo = fine - t.x,
                _ => { v.extend(riga.take()); riga = Some(Tratto { x: p.x, y: p.y, largo: fine - p.x, link: quale.clone() }) }
            }
        }
        v.extend(riga);
    }
    ui.invoke_righello("".into(), 0.0, 0);
    v
}

/// I messaggi appena arrivati ci mettono un attimo a disporsi: si riprova finche' la chat dice di esserci andata. Il segno poi resta un momento.
fn arriva(w: slint::Weak<Principale>, id: SharedString, chat: SharedString, volte: u32) {
    slint::Timer::single_shot(Duration::from_millis(60), move || {
        let Some(ui) = w.upgrade() else { return };
        let s = ui.global::<Stato>();
        if s.get_aperta() != chat || volte == 0 { return s.set_vai("".into()) }
        if s.get_vai_fatto() {
            slint::Timer::single_shot(Duration::from_millis(1600), move || { if let Some(ui) = w.upgrade() { let s = ui.global::<Stato>(); if s.get_vai() == id { s.set_vai("".into()) } } });
            return;
        }
        s.set_vai(if s.get_vai() == id { "".into() } else { id.clone() });
        arriva(w, id, chat, volte - 1);
    });
}

/// Le righe del pannello, e a quale riga comincia ogni gruppo.
fn mostra_emoji(s: &Stato, righe: Vec<emoji::Riga>, usate: bool) {
    let segno = |i: usize| righe.get(i + 1).and_then(|r| r.emoji.first()).map_or("", |e| e.segno);
    let gruppi: Vec<GruppoEmoji> = righe.iter().enumerate().filter(|(_, r)| !r.titolo.is_empty()).map(|(i, r)| GruppoEmoji { segno: if i == 0 && usate { "🕘" } else { segno(i) }.into(), nome: r.titolo.into(), riga: i as i32 }).collect();
    s.set_emoji_gruppi(ModelRc::new(VecModel::from(gruppi)));
    s.set_emoji_righe(ModelRc::new(VecModel::from(righe.into_iter().map(|r| RigaEmoji { titolo: r.titolo.into(), emoji: ModelRc::new(VecModel::from(r.emoji.into_iter().map(|e| Faccina { segno: e.segno.into(), nome: e.nome.into() }).collect::<Vec<_>>())) }).collect::<Vec<_>>())));
}

fn in_png(i: &image::DynamicImage) -> Option<Vec<u8>> {
    let mut b = std::io::Cursor::new(Vec::new());
    i.write_to(&mut b, image::ImageFormat::Png).ok()?;
    Some(b.into_inner())
}

/// Un'immagine incollata diventa un file, e da li' un allegato come gli altri. Resta una settimana: la foto nella chat e' lei.
fn salva_incollata(i: Option<image::DynamicImage>, png: Vec<u8>) -> Option<String> {
    // Telegram accetta foto fino a 10 MB
    const MASSIMO: usize = 9 << 20;
    if !png.starts_with(b"\x89PNG") { return None }
    let (b, estensione) = if png.len() <= MASSIMO { (png, "png") } else {
        let i = match i { Some(i) => i, None => image::load_from_memory_with_format(&png, image::ImageFormat::Png).ok()? };
        let mut b = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 92).encode_image(&i.into_rgb8()).ok()?;
        (b, "jpg")
    };
    let p = file_nuovo("immagine", estensione);
    std::fs::create_dir_all(p.parent()?).ok()?;
    std::fs::write(&p, b).ok()?;
    Some(p.display().to_string())
}

fn incollata(f: &str) -> bool { Path::new(f).parent() == file_nuovo("", "").parent() }

/// Un nome mai usato nella cartella di cio' che nasce qui: vocali registrati e immagini incollate.
fn file_nuovo(cosa: &str, estensione: &str) -> PathBuf {
    let ora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    vocale::cartella(&the_chat::dati::cartella(None)).join(format!("{cosa}-{ora}.{estensione}"))
}

fn minuti(s: f64) -> String { let s = s.max(0.0) as u64; format!("{}:{:02}", s / 60, s % 60) }

fn da_base64(t: &str) -> Option<Vec<u8>> {
    let (mut fuori, mut n, mut bit) = (Vec::with_capacity(t.len() * 3 / 4), 0u32, 0);
    for c in t.bytes().filter(|c| *c != b'=') {
        let v = match c { b'A'..=b'Z' => c - b'A', b'a'..=b'z' => c - b'a' + 26, b'0'..=b'9' => c - b'0' + 52, b'+' => 62, b'/' => 63, _ => return None };
        n = n << 6 | v as u32;
        bit += 6;
        if bit >= 8 { bit -= 8; fuori.push((n >> bit) as u8) }
    }
    Some(fuori)
}

/// Quanto occupano i file, per le impostazioni. Fuori da tutti e due i servizi non c'e' niente da contare.
fn conta_spazio() {
    con(|f, ui| { let s = ui.global::<Stato>(); if !s.get_telegram_dentro() && !s.get_whatsapp_dentro() { return } f.comando_e_poi("file.spazio", Object::new(), |_, ui, r| if let Ok(d) = r {
        let quanti = n(d, "file");
        let (file, resto) = (quanto_pesa(n(d, "byte")), quanto_pesa(n(d, "database")));
        ui.global::<Stato>().set_spazio(if quanti == 1 { trf!("Un file sul {}: {}. Più {} di messaggi salvati.", pc!(), file, resto) } else { trf!("{} file sul {}: {}. Più {} di messaggi salvati.", quanti, pc!(), file, resto) }.into());
    })});
}

fn scarica(file: i64, smetti: bool) {
    std::thread::spawn(move || { let _ = canale::dalla_finestra("/scarica", Object::new().with("file_id", file).with("smetti", smetti)); });
}

/// La lingua della finestra. I testi di `ui/` cambiano da soli; il resto lo riscrive `disegna`.
fn parla(ui: &Principale, quale: &str) {
    let s = ui.global::<Stato>();
    if s.get_lingua() == quale { return }
    s.set_lingua(quale.into());
    let _ = slint::select_bundled_translation(if quale == "it" { "" } else { "en" });
    let cambiata = lingua::scegli((quale == "it") as usize);
    #[cfg(target_os = "macos")]
    if cambiata { sistema::menu() }
    if cambiata && s.get_vista() == "impostazioni" { slint::Timer::single_shot(Duration::ZERO, conta_spazio) }
}

/// Quanto sono grandi testi ed emoji.
fn misura(ui: &Principale, quale: &str) {
    ui.global::<Stato>().set_testi(quale.into());
    ui.global::<Tema>().set_k(match quale { "piccolo" => 0.88, "grande" => 1.2, _ => 1.0 });
}

/// La persona sta guardando la chat: la finestra e' davanti, e mostra le chat.
fn guarda(ui: &slint::Weak<Principale>) -> bool {
    (sistema::in_primo_piano() || prove::GUARDA.load(Ordering::Relaxed)) && ui.upgrade().is_some_and(|ui| ui.global::<Stato>().get_vista() == "chat")
}

fn rimpicciolita(p: &Path, lato: u32) -> Option<Pixel> {
    let i = image::ImageReader::open(p).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let i = if i.width().max(i.height()) > lato { i.thumbnail(lato, lato) } else { i }.into_rgba8();
    Some(Pixel::clone_from_slice(i.as_raw(), i.width(), i.height()))
}

/// Il filo che aspetta il motore, e lo avvia se e' spento. Ogni domanda resta aperta finche' non cambia qualcosa.
fn aspetta(sveglia: mpsc::Sender<Sveglia>) {
    let (mut nota, mut avviato, mut nuovo) = (-1i64, false, true);
    while !CHIUDO.load(Ordering::Relaxed) {
        match canale::dalla_finestra("/attendi", Object::new().with("revisione", nota)) {
            Ok(r) => {
                avviato = false;   // se si spegne lo si riavvia
                let (r2, apri) = (n(&r, "revisione"), n(&r, "apri"));
                #[cfg(target_os = "macos")]
                for a in lista(&r, "avvisi") { sistema::avvisa(a) }
                let cambiato = r2 != nota || apri != 0 || nuovo;
                nota = r2;
                if cambiato && sveglia.send(Sveglia::Cambiato { apri, argomento: n(&r, "apri_argomento"), nuovo: std::mem::take(&mut nuovo) }).is_err() { return }
            }
            Err(Muto::Spento) => {
                (nota, nuovo) = (-1, true);
                if CHIUDO.load(Ordering::Relaxed) { return }
                if !avviato { avviato = true; sistema::avvia_motore(); }
                std::thread::sleep(Duration::from_millis(300));
            }
            Err(Muto::Porta(_) | Muto::Altro) => {
                avverti(tr("La porta del motore è occupata da un altro programma: scegline un'altra con THECHAT_PORT."));
                std::thread::sleep(Duration::from_secs(5));
            }
            Err(Muto::Estraneo(_)) => {
                (nota, nuovo) = (-1, true);
                avverti(tr("Il motore acceso non riconosce questa finestra: è di un altro utente del computer, di un'altra versione, o usa un'altra cartella dei dati. Spegnilo, o scegli un'altra porta con THECHAT_PORT."));
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    }
}

/// Il filo che porta la vista alla finestra, quando la persona o il motore lo svegliano. Per il resto dorme.
fn ascolta(sveglie: mpsc::Receiver<Sveglia>) {
    let (mut giro, mut detto) = (Giro::default(), None);
    let mut ultima = std::time::Instant::now() - Duration::from_secs(1);
    let (mut rileggi, mut aprire) = (false, (0, 0));
    loop {
        // quando arrivano tante novita' insieme se ne disegna una ogni 400 ms; la persona non aspetta mai
        let presto = Duration::from_millis(400).saturating_sub(ultima.elapsed());
        let prima = if rileggi { match sveglie.recv_timeout(presto) { Ok(x) => Some(x), Err(mpsc::RecvTimeoutError::Timeout) => None, Err(_) => return } } else { match sveglie.recv() { Ok(x) => Some(x), Err(_) => return } };
        let mut subito = prima.is_none();
        for x in prima.into_iter().chain(std::iter::from_fn(|| sveglie.try_recv().ok())) {
            match x {
                Sveglia::Giro(g) => { subito |= g.subito; giro = g }
                Sveglia::Cambiato { apri, argomento, nuovo } => { rileggi = true; if nuovo { detto = None } if apri != 0 { aprire = (apri, argomento) } }
            }
        }
        let ora = (giro.chat, giro.argomento, giro.attiva);
        if detto != Some(ora) && canale::dalla_finestra("/revisione", Object::new().with("attiva", giro.attiva).with("chat", giro.chat).with("argomento", giro.argomento)).is_ok() { detto = Some(ora) }
        let (apri, argomento) = std::mem::take(&mut aprire);
        if apri != 0 { let _ = slint::invoke_from_event_loop(move || { con(|f, ui| f.apri_da_fuori(ui, apri, argomento)); }); }
        if !subito && (!rileggi || ultima.elapsed() < Duration::from_millis(400)) { continue }
        let corpo = Object::new().with("gruppo", giro.gruppo);
        let corpo = if giro.chat == 0 { corpo } else { corpo.with("chat", giro.chat).with("argomento", giro.argomento).with("quanti", giro.quanti).with("perno", giro.perno) };
        ultima = std::time::Instant::now();
        if let Ok(v) = canale::dalla_finestra("/vista", corpo) {
            rileggi = false;
            let _ = slint::invoke_from_event_loop(move || { con(|f, ui| { f.vista = v; f.disegna(ui); f.riprova(ui) }); });
        }
    }
}

fn ferma_moto(m: &mut Option<Arc<AtomicBool>>) { if let Some(s) = m.take() { s.store(true, Ordering::Relaxed) } }

fn maiuscola(t: &str) -> String { let mut c = t.chars(); c.next().map_or(String::new(), |p| p.to_uppercase().chain(c).collect()) }

/// Un comando che risponde con un elenco.
fn elenca(id: &'static str, params: Object, poi: impl FnOnce(&mut Finestra, &Principale, Result<Vec<Object>, ()>) + Send + 'static) {
    let corpo = Object::new().with("id", id).with("params", params).with("finestra", true).with("limit", 100_000i64);
    std::thread::spawn(move || {
        let v = canale::dalla_finestra("/commands", corpo).ok().filter(|o| b(o, "ok")).map(|o| lista(&o, "results").first().map(|r| lista(r, "data").into_iter().cloned().collect()).unwrap_or_default());
        let _ = slint::invoke_from_event_loop(move || { con(|f, ui| poi(f, ui, v.ok_or(()))); });
    });
}

fn avverti(testo: &'static str) { let _ = slint::invoke_from_event_loop(move || { con(|f, ui| f.dice(ui, testo)); }); }

fn collega(ui: &Principale) {
    let (manda, sveglie) = mpsc::channel();
    let (righe, quadri) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
    F.set(Some(Finestra {
        ui: ui.as_weak(), sveglia: manda.clone(), giro: Giro::default(), vista: Object::new(), bozza_nota: String::new(), sopra: Sopra::Niente,
        foto: HashMap::new(), codice: String::new(), scheda: None, votando: false, voci: Vec::new(), trovati: Vec::new(), trovate: Vec::new(), cerca_giro: 0, nuovo: Default::default(), nuove_scelte: Default::default(), messaggi: Vec::new(), righe: righe.clone(), letti: 0, fissati: Vec::new(), fissato: 0, vai: 0, guasti: 0, avvisi: 0, luogo: Luogo::Chat, prima: Luogo::Chat, attesi: Vec::new(), figure: HashMap::new(), quadri: quadri.clone(), pacchetti: Vec::new(), elenco: Vec::new(), elenco_visto: Default::default(), elenco_giro: 0, audio: None, ascolti: 0, registra: None, gira: None, visore: 0, video: None,
    }));
    // prima che il motore risponda la lingua si legge da qui
    parla(ui, lingua::LINGUE[the_chat::dati::leggi_impostazioni(&the_chat::dati::cartella(None)).0.lingua]);
    let s = ui.global::<Stato>();
    s.set_pc(pc!().into());
    if cfg!(target_os = "macos") { s.set_carattere_emoji("Apple Color Emoji".into()) }
    s.set_sistema(sistema!().into());
    s.set_versione(env!("CARGO_PKG_VERSION").into());
    s.set_messaggi(righe.into());
    s.set_sticker(quadri.into());
    s.set_passo("attesa".into());
    s.set_passo_detto(tr("Un momento…").into());
    #[cfg(feature = "discord")]
    discord::collega(ui);
    s.on_chiudi(chiudi);
    s.on_scegli_servizio(|q| { con(|f, ui| { let s = ui.global::<Stato>(); if q != s.get_servizio() { if f.occupata(ui) { return } f.lascia(ui) } s.set_servizio(q); s.set_passo_errore("".into()); s.set_vista("chat".into()); f.vai(ui, Luogo::Chat) }); });
    s.on_apri(|id| { con(|f, ui| { let (c, a) = leggi_id(&id); f.scegli(ui, c, a) }); });
    s.on_apri_archivio(|| { con(|f, ui| f.vai(ui, Luogo::Archivio)); });
    s.on_indietro(|| { con(|f, ui| { let dove = if matches!(f.luogo, Luogo::Gruppo(_)) { f.prima } else { Luogo::Chat }; f.vai(ui, dove) }); });
    s.on_visore_chiudi(|| { con(|f, ui| f.chiudi_visore(ui)); });
    s.on_visore_vai(|passo| { con(|f, ui| f.altra_foto(ui, passo as i64)); });
    s.on_visore_cosa(|cosa| { con(|f, ui| f.su_messaggio(ui, f.visore, &cosa)); });
    s.on_unisciti_via(|| { con(|f, _| f.comando("chat.unisciti", Object::new().with("chat", id_chat(f.giro.chat)))); });
    s.on_cerca(|_| { con(|f, ui| f.cerca(ui, Cerca::Scritto)); });
    s.on_cerca_in(|q| { con(|f, ui| f.cerca(ui, Cerca::In(q))); });
    s.on_sondaggio_apri(|| { con(|f, ui| f.sondaggio_apri(ui)); });
    s.on_sondaggio_domanda(|t| { con(|f, ui| f.sondaggio_scritto(ui, None, &t)); });
    s.on_sondaggio_scelta(|i, t| { con(|f, ui| f.sondaggio_scritto(ui, Some(i as usize), &t)); });
    s.on_sondaggio_crea(|| { con(|f, ui| f.sondaggio_crea(ui)); });
    s.on_cerca_via(|| { con(|f, ui| f.cerca(ui, Cerca::Invio)); });
    s.on_apri_trovato(|id| { con(|f, ui| if !f.occupata(ui) {
        // da adesso ha una chat: quando entra nell'elenco non si mostra due volte
        let chi = id.to_string();
        f.comando_e_poi("contatti.apri", Object::new().with("contatto", id.as_str()), move |f, ui, r| if let Ok(r) = r {
            if let Some(o) = f.trovati.iter_mut().find(|o| t(o, "id") == chi) { o.set("chat", t(r, "id")) }
            f.apri(ui, n(r, "chat"), 0)
        })
    }); });
    s.on_invia(|t| { con(|f, ui| f.invia(ui, &t)); });
    s.on_su_chat(|id, cosa, v| { con(|f, _| {
        let (chat, argomento) = leggi_id(&id);
        let p = Object::new().with("chat", id_chat(chat));
        let p = if argomento == 0 { p } else { p.with("argomento", argomento) };
        match cosa.as_str() { "archivia" => f.comando("chat.archivia", p.with("archiviata", v)), "fissa" => f.comando("chat.fissa", p.with("fissata", v)), "silenzia" => f.comando("chat.silenzia", p.with("silenziata", v)),
            "esci" | "elimina" => {
                // su WhatsApp, usciti da un gruppo, la chat resta da leggere
                let sparisce = cosa == "elimina" || servizio_di(chat) == TELEGRAM;
                f.comando_e_poi(if cosa == "esci" { "chat.esci" } else { "chat.elimina" }, p, move |f, ui, r| if r.is_ok() && sparisce && f.giro.chat == chat { f.lascia(ui) })
            }
            _ => f.comando("chat.segna", p.with("letta", v)) }
    }); });
    s.on_vai_al_fissato(|| { con(|f, ui| f.vai_al_fissato(ui)); });
    s.on_su_messaggio(|id, cosa| { con(|f, ui| f.su_messaggio(ui, id.parse().unwrap_or(0), &cosa)); });
    s.on_inoltra_cerca(|cerca| { con(|f, ui| {
        let v = f.a_chi(&cerca);
        ui.global::<Stato>().set_inoltra_chat(ModelRc::new(VecModel::from(v)));
    }); });
    s.on_inoltra_a(|id| { con(|f, ui| {
        let s = ui.global::<Stato>();
        let (messaggio, a) = (s.get_inoltra().parse::<i64>().unwrap_or(0), leggi_id(&id).0);
        s.set_inoltra("".into());
        let p = Object::new().with("chat", id_chat(f.giro.chat)).with("messaggio", messaggio).with("a", id_chat(a));
        f.comando_e_poi("messaggi.inoltra", p, move |f, ui, r| if r.is_ok() && f.giro.chat != a { f.apri(ui, a, 0) });
    }); });
    // tolto l'allegato, la risposta resta
    s.on_togli_sopra(|| { con(|f, ui| { let resta = if let Sopra::File(_, Some(a)) = f.sopra { Sopra::Rispondi(a) } else { Sopra::Niente }; f.metti_sopra(ui, resta) }); });
    s.on_allega(|| { std::thread::spawn(|| if let Some(file) = sistema::scegli_file() {
        let _ = slint::invoke_from_event_loop(move || { con(|f, ui| f.allega(ui, file)); });
    }); });
    s.on_incolla(|| con(|f, ui| f.incolla(ui)).unwrap_or(false));
    s.on_piu_vecchi(|| { con(|f, ui| f.piu_vecchi(ui)); });
    s.on_piu_nuovi(|| { con(|f, ui| f.piu_nuovi(ui)); });
    s.on_in_fondo(|| { con(|f, ui| f.in_fondo(ui)); });
    s.on_chiedi_reazioni(|id| { con(|f, ui| f.reazioni(ui, id)); });
    // dove stanno i link sullo schermo: li misura il righello, un carattere per volta
    let w = ui.as_weak();
    s.on_tratti(move |testo, largo| { let mut v = Vec::new(); if let Some(ui) = w.upgrade() { v = tratti(&ui, &testo, largo) } ModelRc::new(VecModel::from(v)) });
    s.on_fra_poco(|| slint::Timer::single_shot(Duration::from_millis(1), || {}));
    s.on_emoji_apri(|| { con(|f, ui| {
        let s = ui.global::<Stato>();
        if s.get_sticker_aperti() {
            s.set_emoji_righe(ModelRc::default());
            s.set_emoji_gruppi(ModelRc::default());
            s.set_emoji_aperta(true);
            return f.sticker_apri(ui);
        }
        f.svuota_elenco(ui);
        mostra_emoji(&s, emoji::tutte(&[]), false);
        s.set_emoji_aperta(true);
        std::thread::spawn(|| {
            let r = canale::dalla_finestra("/emoji", Object::new());
            let usate: Vec<String> = r.ok().and_then(|o| Some(o.get("usate")?.as_list()?.iter().filter_map(Value::as_str).map(str::to_string).collect())).unwrap_or_default();
            // se intanto si e' cercato o chiuso, non si tocca
            let _ = slint::invoke_from_event_loop(move || { con(|_, ui| { let s = ui.global::<Stato>(); if !usate.is_empty() && s.get_emoji_aperta() && s.get_emoji_cercata().is_empty() { mostra_emoji(&s, emoji::tutte(&usate), true) } }); });
        });
    }); });
    // chiuso il pannello, l'elenco non resta in memoria
    s.on_emoji_chiudi(|| { con(|f, ui| { f.svuota_elenco(ui); let s = ui.global::<Stato>(); s.set_emoji_aperta(false); s.set_emoji_cercata("".into()); s.set_emoji_righe(ModelRc::default()); s.set_emoji_gruppi(ModelRc::default()); }); alleggerisci() });
    s.on_emoji_cerca(|t| { con(|_, ui| mostra_emoji(&ui.global::<Stato>(), if t.trim().is_empty() { emoji::tutte(&[]) } else { emoji::cerca(&t) }, false)); });
    // entra nella casella come se fosse un tasto: dove sta il cursore, e Ctrl+Z la toglie
    let w = ui.as_weak();
    s.on_emoji_metti(move |e| {
        let w = w.clone();
        slint::Timer::single_shot(Duration::ZERO, move || {
            let Some(ui) = w.upgrade() else { return };
            ui.window().dispatch_event(slint::platform::WindowEvent::KeyPressed { text: e.clone() });
            ui.window().dispatch_event(slint::platform::WindowEvent::KeyReleased { text: e.clone() });
            std::thread::spawn(move || { let _ = canale::dalla_finestra("/emoji", Object::new().with("usata", e.as_str())); });
        });
    });
    s.on_apri_link(|l| sistema::apri_sito(&link::indirizzo(&l)));
    s.on_apri_sito(|| sistema::apri_sito("https://my.telegram.org/apps"));
    // dal disegno, che puo' cadere dentro un altro lavoro: dopo
    s.on_sticker_si_vede(|id, si| slint::Timer::single_shot(Duration::ZERO, move || { con(|f, ui| f.sticker_si_vede(ui, id.parse().unwrap_or(0), si)); }));
    s.on_sticker_righe(|da, a| slint::Timer::single_shot(Duration::ZERO, move || { con(|f, ui| f.sticker_righe(ui, da.max(0) as usize, a.max(0) as usize)); }));
    s.on_sticker_manda(|i| { con(|f, ui| f.sticker_manda(ui, i.max(0) as usize)); });
    s.on_sticker_carica(|i| { con(|f, ui| f.sticker_carica(ui, i.max(0) as usize)); });
    s.on_testi_cambia(|quale| { con(|f, ui| { misura(ui, &quale); f.comando("settings.cambia", Object::new().with("testi", quale.as_str())) }); });
    s.on_lingua_cambia(|quale| { con(|f, _| f.comando("settings.cambia", Object::new().with("lingua", quale.as_str()))); });
    s.on_interruttore(|nome, v| { con(|f, _| f.comando("settings.cambia", Object::new().with(nome.as_str(), v))); });
    s.on_esci(|q| entra("esci", if q == 0 { "whatsapp" } else { "telegram" }, ""));
    s.on_entra(|passo, uno, due| entra(&passo, &uno, &due));
    s.on_sguardo(|| { slint::Timer::single_shot(Duration::ZERO, || { con(|f, ui| f.sguardo(ui)); }) });
    s.on_visore_pausa(|| { con(|f, _| f.al_video(filmato::Ordine::Pausa)); });
    s.on_visore_salta(|dove| { con(|f, _| f.al_video(filmato::Ordine::Vai(dove as f64))); });
    s.on_visore_suono(|muto| { con(|f, _| f.al_video(filmato::Ordine::Muto(muto))); });
    s.on_suona_salta(|dove| { con(|f, _| if let Some((_, v, _)) = &f.audio { let _ = v.send(filmato::Ordine::Vai(dove as f64)); }); });
    s.on_suona_cambia(|| { con(|f, ui| {
        let s = ui.global::<Stato>();
        let v = if s.get_suona_veloce() < 1.2 { 1.5 } else if s.get_suona_veloce() < 1.8 { 2.0 } else { 1.0 };
        s.set_suona_veloce(v);
        if let Some((_, x, _)) = &f.audio { let _ = x.send(filmato::Ordine::Veloce(v as f64)); }
    }); });
    s.on_registra_via(|| { con(|f, ui| f.registra(ui)); });
    s.on_registra_fine(|manda| { con(|f, _| if let Some(r) = &f.registra { let _ = r.send(if manda { microfono::Fine::Tieni } else { microfono::Fine::Butta }); }); });
    s.on_conta_spazio(|| { slint::Timer::single_shot(Duration::ZERO, conta_spazio) });
    s.on_svuota(|| { con(|f, ui| {
        f.chiudi_visore(ui);
        f.ferma(ui);
        f.ferma_audio(ui);
        ui.global::<Stato>().set_spazio(tr("Elimino…").into());
        // le immagini gia' disegnate restano finche' si guarda questa chat
        f.comando_e_poi("file.svuota", Object::new(), |_, _, _| slint::Timer::single_shot(Duration::ZERO, conta_spazio));
    }); });
    sistema::al_cambio_di_finestra(|| slint::Timer::single_shot(Duration::ZERO, || { con(|f, ui| f.sguardo(ui)); }));
    std::thread::spawn(move || aspetta(manda));
    std::thread::spawn(move || ascolta(sveglie));
}

/// Un passo dell'accesso, mandato al motore: non e' un comando, e non lascia eventi.
fn entra(passo: &str, uno: &str, due: &str) {
    con(|_, ui| { let s = ui.global::<Stato>(); s.set_passo_lavora(true); s.set_passo_errore("".into()) });
    let c = Object::new().with("passo", passo);
    let c = if passo == "esci" { c.with("servizio", uno) } else if passo == "api" { c.with("api_id", uno).with("api_hash", due) } else { c.with("valore", uno) };
    std::thread::spawn(move || {
        let r = canale::dalla_finestra("/accesso", c);
        let _ = slint::invoke_from_event_loop(move || { con(|f, ui| {
            let s = ui.global::<Stato>();
            s.set_passo_lavora(false);
            match r { Ok(o) if b(&o, "ok") => {} Ok(o) => s.set_passo_errore(t(&o, "error").into()), Err(_) => s.set_passo_errore(tr("il motore non risponde").into()) }
            f.sveglia();
        }); });
    });
}

/// Il tasto che chiude. Su Windows con «Resta collegato» resta il motore, che mostra gli avvisi da solo; sul Mac li mostra la
/// finestra, che si nasconde nella barra dei menu.
fn chiudi_o_nascondi() {
    #[cfg(target_os = "macos")]
    if con(|f, ui| {
        if !ui.global::<Stato>().get_resta_acceso() { return false }
        f.lascia(ui);
        f.giro.attiva = false;
        f.sveglia_cosi();
        true
    }) == Some(true) {
        #[cfg(feature = "discord")]
        discord::riposa();
        if let Some(ui) = con(|_, ui| ui.clone_strong()) { sistema::nascondi(&ui) }
        return
    }
    chiudi()
}

/// Alla chiusura la bozza si salva, e il motore si spegne se deve.
fn chiudi() {
    if CHIUDO.swap(true, Ordering::Relaxed) { return }
    #[cfg(feature = "discord")]
    discord::lascia();
    let cosa = con(|f, ui| {
        f.ferma(ui);
        f.ferma_video(ui);
        f.ferma_audio(ui);
        if let Some(r) = f.registra.take() { let _ = r.send(microfono::Fine::Butta); }
        let _ = ui.hide();
        let s = ui.global::<Stato>();
        let scritto = s.get_bozza().to_string();
        let da_salvare = f.giro.chat != 0 && !matches!(f.sopra, Sopra::Modifica(_)) && scritto != f.bozza_nota;
        (da_salvare.then(|| f.qui().with("testo", scritto)), s.get_resta_acceso() && cfg!(windows))
    });
    let ultime = move || {
        let Some((bozza, resta)) = cosa else { return true };
        if let Some(p) = bozza { let _ = canale::dalla_finestra("/commands", Object::new().with("id", "messaggi.bozza").with("params", p).with("finestra", true)); }
        let _ = canale::dalla_finestra("/revisione", Object::new().with("attiva", false).with("chat", 0i64));
        resta || canale::dalla_finestra("/spegni", Object::new()).is_ok()
    };
    // non basta chiedere al giro degli eventi di finire: se non lo fa, la finestra resta in memoria e non se ne apre un'altra
    #[cfg(not(target_os = "macos"))]
    {
        ultime();
        #[cfg(feature = "discord")]
        discord::aspetta();
        std::process::exit(0)
    }
    // macOS vuole che il giro continui, e dopo la chiusura non deve restare nessun processo
    #[cfg(target_os = "macos")]
    { sistema::togli_avvisi(); std::thread::spawn(move || { let sentito = ultime(); sistema::aspetta_il_motore(sentito); sistema::fine() }); }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(target_os = "macos")]
    sistema::parca();
    let argomenti: Vec<String> = std::env::args().collect();
    let gesti = argomenti.iter().position(|a| a == "--gesti").and_then(|i| argomenti.get(i + 1));
    if gesti.is_none() && !sistema::unica() { return Ok(()) }
    // il disegno su processore: poca memoria, e niente scheda video occupata a finestra ferma
    if std::env::var_os("SLINT_BACKEND").is_none() { std::env::set_var("SLINT_BACKEND", "winit-skia-software") }
    #[cfg(target_os = "macos")]
    sistema::cornice_del_mac()?;
    let ui = Principale::new()?;
    ui.set_in_prova(prove::in_prova());
    #[cfg(target_os = "macos")]
    sistema::parti(&ui);
    collega(&ui);
    ui.window().on_close_requested(|| { chiudi_o_nascondi(); slint::CloseRequestResponse::HideWindow });
    if let Some(gesti) = gesti {
        prove::gesti(&ui, gesti);
        slint::run_event_loop_until_quit()?;
        return Ok(());
    }
    ui.show()?;
    #[cfg(all(windows, feature = "discord"))]
    discord::appena_c_e(&ui);
    let w = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(50), move || sistema::angoli_tondi(&w.unwrap()));
    slint::run_event_loop_until_quit()?;
    Ok(())
}
