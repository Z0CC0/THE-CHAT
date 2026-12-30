//! LE CHAT COME LE VEDE IL MOTORE: chat, persone e stato dell'accesso, tenuti in pari con le novita' di TDLib e del
//! ponte di WhatsApp, che le dice allo stesso modo. Un modello solo: gli id di WhatsApp stanno tutti da `DA_WHATSAPP` in su.
//! Qui niente rete: `applica` prende una novita' e cambia il modello. I messaggi non si tengono in memoria:
//! li conserva ogni servizio nel suo database cifrato, e si chiedono quando servono.
use std::collections::{HashMap, HashSet};

use crate::json::{Object, Value};
use crate::lingua::{tr, traduci};
use crate::td::tipo;
use crate::trf;

pub const WHATSAPP: usize = 0;
pub const TELEGRAM: usize = 1;
pub const NOMI: [&str; 2] = ["WhatsApp", "Telegram"];
/// Il primo id di WhatsApp: quelli di Telegram stanno tutti sotto, e tutti stanno nei 53 bit del JSON.
pub const DA_WHATSAPP: i64 = 1 << 52;

/// Di quale servizio e' una chat, una persona o un file.
pub fn servizio_di(id: i64) -> usize { if id >= DA_WHATSAPP { WHATSAPP } else { TELEGRAM } }

#[derive(Clone, Debug, Default)]
pub struct Servizio {
    pub accesso: Accesso,
    pub collegato: bool,
    /// Suggerimento della password di Telegram, o perche' WhatsApp chiede un altro codice.
    pub suggerimento: String,
    /// Il codice QR da inquadrare. Lo vede solo la finestra.
    pub codice: String,
    pub io: i64,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub enum Accesso { #[default] Spento, Parametri, Telefono, Codice, Password, Qr, Altro(String), Pronto, Uscita, Chiuso }

impl Accesso {
    pub fn nome(&self) -> String {
        match self {
            Accesso::Spento | Accesso::Chiuso => "spento",
            Accesso::Parametri => "mancano api_id e api_hash",
            Accesso::Telefono => "serve il numero",
            Accesso::Codice => "serve il codice",
            Accesso::Password => "serve la password",
            Accesso::Qr => "serve il codice QR",
            Accesso::Altro(perche) => return traduci(perche),
            Accesso::Pronto => "collegato",
            Accesso::Uscita => "in uscita",
        }.into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum Genere { #[default] Privata, Gruppo, Canale, Segreta }

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Messaggio {
    pub id: i64, pub chat: i64, pub argomento: i64, pub mio: bool, pub autore: String, pub testo: String, pub tipo: String, pub data: i64,
    pub modificato: bool, pub fissato: bool, pub letto: bool, pub in_invio: bool, pub fallito: bool,
    pub risponde_a: Option<i64>, pub reazioni: Vec<(String, i64, bool)>, pub file: Option<Allegato>, pub sondaggio: Option<Box<Sondaggio>>,
}

/// Un sondaggio, con le scelte nell'ordine in cui si mostrano.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Sondaggio {
    pub scelte: Vec<Scelta>, pub votanti: i64, pub piu: bool, pub cambia: bool, pub chiuso: bool, pub quiz: bool, pub anonimo: bool,
    /// Vuoto se si puo' votare.
    pub perche: String,
}

/// `posto` e' il numero con cui la chiama il servizio, che puo' mostrarle in un altro ordine.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Scelta { pub posto: i64, pub testo: String, pub voti: i64, pub percento: i64, pub mia: bool, pub giusta: Option<bool> }

impl Sondaggio {
    pub fn votato(&self) -> bool { self.scelte.iter().any(|s| s.mia) }
    pub fn si_vota(&self) -> bool { self.perche.is_empty() && !self.chiuso && (self.cambia || !self.votato()) }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Allegato {
    pub id: i64, pub nome: String, pub byte: i64, pub percorso: Option<String>,
    /// Quanto ne e' passato, mentre scende o sale.
    pub percento: Option<i64>,
    /// Le misure di foto, video e gif, e la loro immagine ferma (il file, e dov'e' se e' arrivato).
    pub largo: i64, pub alto: i64, pub miniatura: Option<(i64, Option<String>)>,
    /// La stessa immagine, minuscola e sfocata, arrivata insieme al messaggio (JPEG in base64): si vede senza scaricare niente.
    pub mini: String,
    /// Quanto dura un vocale o un audio; 0 se non si sa.
    pub secondi: i64,
    /// Perche' l'ultimo scaricamento non e' riuscito, e quale volta era (lo dice solo il ponte di WhatsApp).
    pub guasto: String, pub guasto_giro: i64,
}

/// Una delle chat dentro un gruppo diviso in argomenti.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Argomento {
    pub id: i64, pub nome: String, pub chiuso: bool, pub nascosto: bool, pub ordine: i64, pub fissato: bool, pub non_letti: i64,
    pub letti_da_me: i64, pub letti_da_loro: i64, pub muta: Option<bool>, pub bozza: String, pub ultimo: Option<Messaggio>,
}

#[derive(Clone, Debug, Default)]
pub struct Chat {
    pub id: i64, pub titolo: String, pub genere: Genere, pub altro: i64, pub ordine: i64, pub fissata: bool, pub non_letti: i64,
    pub segnata: bool, pub muta: Option<bool>, pub bozza: String, pub ultimo: Option<Messaggio>, pub letti_da_loro: i64, pub letti_da_me: i64,
    pub foto: Option<Allegato>, pub ordine_archivio: i64, pub fissata_archivio: bool,
}

impl Chat {
    pub fn archiviata(&self) -> bool { self.ordine == 0 && self.ordine_archivio != 0 }
    pub fn in_cima(&self) -> bool { if self.archiviata() { self.fissata_archivio } else { self.fissata } }
}

#[derive(Clone, Debug, Default)]
struct Persona { nome: String, online_fino_a: i64, visto: i64 }

#[derive(Clone, Debug, Default)]
pub struct Modello {
    pub servizi: [Servizio; 2],
    pub chat: HashMap<i64, Chat>,
    persone: HashMap<i64, Persona>,
    membri: HashMap<i64, i64>,
    /// I gruppi e i canali da cui si e' usciti.
    lasciati: HashSet<i64>,
    /// I supergruppi divisi in argomenti.
    forum: HashSet<i64>,
    /// Gli argomenti gia' chiesti, per chat; `vecchi` sono quelli da richiedere.
    pub argomenti: HashMap<i64, Vec<Argomento>>,
    pub vecchi: HashSet<i64>,
    /// Silenziate di serie: chat a due, gruppi, canali.
    mute: [bool; 3],
    /// La chat che la finestra mostra (0: nessuna).
    pub guardata: i64,
    /// I messaggi fissati gia' chiesti, dal piu' recente, per chat e argomento. Se ne cambia uno si richiedono.
    pub fissati: HashMap<(i64, i64), Vec<Messaggio>>,
    /// Cresce quando `fissati` non vale piu': una risposta partita prima si butta.
    pub fissati_giro: u64,
    /// Le chat aperte dalla ricerca: finche' non ci si scrive non stanno in nessun elenco, ma si possono nominare.
    pub cercate: HashSet<i64>,
    /// I gruppi e i canali a cui si e' chiesto di entrare, e decide chi li amministra.
    pub richiesti: HashSet<i64>,
    /// I gruppi in cui si e' amministratori anonimi.
    anonimi: HashSet<i64>,
    /// Cresce a ogni cambiamento che si vede: la finestra rilegge quando cambia.
    pub revisione: u64,
}

fn n(o: &Object, k: &str) -> i64 {
    match o.get(k) {
        Some(Value::Str(s)) => s.parse().unwrap_or(0),   // gli int64 di TDLib arrivano come testo
        Some(v) => v.as_integer().unwrap_or(0),
        None => 0,
    }
}
fn t<'a>(o: &'a Object, k: &str) -> &'a str { o.get(k).and_then(Value::as_str).unwrap_or("") }
fn b(o: &Object, k: &str) -> bool { matches!(o.get(k), Some(Value::Bool(true))) }
fn ogg<'a>(o: &'a Object, k: &str) -> Option<&'a Object> { o.get(k).and_then(Value::as_object) }
fn lista<'a>(o: &'a Object, k: &str) -> &'a [Value] { o.get(k).and_then(Value::as_list).unwrap_or(&[]) }
fn formattato(o: &Object, k: &str) -> String { ogg(o, k).map(|f| t(f, "text").to_string()).unwrap_or_default() }

fn allegato(file: Option<&Object>, nome: &str) -> Option<Allegato> {
    let f = file?;
    let (locale, remoto) = (ogg(f, "local"), ogg(f, "remote"));
    let byte = n(f, "size").max(n(f, "expected_size"));
    let passati = locale.filter(|l| b(l, "is_downloading_active")).map(|l| n(l, "downloaded_size")).or(remoto.filter(|r| b(r, "is_uploading_active")).map(|r| n(r, "uploaded_size")));
    Some(Allegato {
        id: n(f, "id"), nome: nome.into(), byte, percento: passati.map(|p| (p * 100 / byte.max(1)).clamp(0, 99)),
        percorso: locale.filter(|l| b(l, "is_downloading_completed")).map(|l| t(l, "path").to_string()).filter(|p| !p.is_empty()),
        guasto: locale.map(|l| t(l, "guasto").to_string()).unwrap_or_default(), guasto_giro: locale.map_or(0, |l| n(l, "guasto_giro")),
        ..Allegato::default()
    })
}

fn mini(o: &Object) -> String { ogg(o, "minithumbnail").map(|m| t(m, "data").to_string()).unwrap_or_default() }

/// Uno sticker, con le sue misure. Il nome dice il formato.
pub fn sticker(s: &Object) -> Option<Allegato> {
    let nome = match ogg(s, "format").map(tipo) { Some("stickerFormatTgs") => "sticker.tgs", Some("stickerFormatWebm") => "sticker.webm", _ => "sticker.webp" };
    Some(Allegato { largo: n(s, "width"), alto: n(s, "height"), ..allegato(ogg(s, "sticker"), nome)? })
}

/// Il tipo in una parola, il testo (o la didascalia) e il file di un contenuto.
fn contenuto(c: &Object) -> (String, String, Option<Allegato>) {
    let did = || formattato(c, "caption");
    let di = |fuori: &str, dentro: &str, nome: &str| ogg(c, fuori).and_then(|x| {
        let mut a = allegato(ogg(x, dentro), if t(x, "file_name").is_empty() { nome } else { t(x, "file_name") })?;
        (a.largo, a.alto, a.mini, a.secondi) = (n(x, "width"), n(x, "height"), mini(x), n(x, "duration"));
        // solo i formati che la finestra sa disegnare
        let ferma = ogg(x, "thumbnail").filter(|m| matches!(ogg(m, "format").map(tipo), Some("thumbnailFormatJpeg" | "thumbnailFormatPng" | "thumbnailFormatWebp")));
        a.miniatura = ferma.and_then(|m| allegato(ogg(m, "file"), "")).map(|f| (f.id, f.percorso));
        Some(a)
    });
    let (tipo, testo, file) = match tipo(c) {
        "messageText" => ("testo", formattato(c, "text"), None),
        "messagePhoto" => {
            let grande = ogg(c, "photo").and_then(|p| lista(p, "sizes").iter().filter_map(Value::as_object).max_by_key(|s| n(s, "width") * n(s, "height")));
            ("foto", did(), grande.and_then(|s| Some(Allegato { largo: n(s, "width"), alto: n(s, "height"), mini: ogg(c, "photo").map(mini).unwrap_or_default(), ..allegato(ogg(s, "photo"), "foto.jpg")? })))
        }
        "messageVideo" => ("video", did(), di("video", "video", "video.mp4")),
        "messageDocument" => ("file", did(), di("document", "document", "file")),
        "messageAudio" => ("audio", did(), di("audio", "audio", "audio.mp3")),
        "messageAnimation" => ("gif", did(), di("animation", "animation", "gif.mp4")),
        "messageVoiceNote" => ("vocale", did(), di("voice_note", "voice", "vocale.ogg")),
        "messageVideoNote" => ("videomessaggio", String::new(), di("video_note", "video", "video.mp4")),
        "messageSticker" => { let s = ogg(c, "sticker"); ("sticker", s.map(|s| t(s, "emoji").to_string()).unwrap_or_default(), s.and_then(sticker)) }
        "messageAnimatedEmoji" => ("testo", t(c, "emoji").to_string(), None),
        "messageCall" => ("chiamata", String::new(), None),
        "messageLocation" => ("posizione", String::new(), None),
        "messageContact" => ("contatto", String::new(), None),
        "messagePoll" => ("sondaggio", ogg(c, "poll").map(|p| formattato(p, "question")).unwrap_or_default(), None),
        "messageExpiredPhoto" | "messageExpiredVideo" | "messageExpiredVoiceNote" | "messageExpiredVideoNote" => ("scaduto", String::new(), None),
        "messageSoloDalTelefono" => ("solo dal telefono", String::new(), None),   // «visualizza una volta» di WhatsApp
        _ if servizio(c).is_some() => ("servizio", String::new(), None),   // il testo lo completa `messaggio`, che sa di chi e'
        _ => ("altro", String::new(), None),
    };
    (tipo.into(), testo, file)
}

fn sondaggio(c: &Object) -> Option<Box<Sondaggio>> {
    let p = ogg(c, "poll").filter(|_| tipo(c) == "messagePoll")?;
    let genere = ogg(p, "type");
    let quiz = genere.map(tipo) == Some("pollTypeQuiz");
    let giuste: Vec<i64> = genere.map(|g| lista(g, "correct_option_ids")).unwrap_or(&[]).iter().filter_map(Value::as_integer).collect();
    let mut scelte: Vec<Scelta> = lista(p, "options").iter().filter_map(Value::as_object).enumerate().map(|(i, s)| Scelta {
        posto: i as i64, testo: formattato(s, "text"), voti: n(s, "voter_count"), percento: n(s, "vote_percentage"), mia: b(s, "is_chosen"),
        giusta: (!giuste.is_empty()).then(|| giuste.contains(&(i as i64))),
    }).collect();
    let ordine: Vec<i64> = lista(p, "option_order").iter().filter_map(Value::as_integer).collect();
    if ordine.len() == scelte.len() { scelte.sort_by_key(|s| ordine.iter().position(|x| *x == s.posto)) }
    let perche = match ogg(p, "vote_restriction_reason").map(tipo) {
        None | Some("pollVoteRestrictionReasonClosed") => "",
        Some("pollVoteRestrictionReasonYetUnsent" | "pollVoteRestrictionReasonScheduled") => tr("il sondaggio non è ancora partito"),
        Some("pollVoteRestrictionReasonCountryRestricted") => tr("questo sondaggio è riservato ad altri Paesi"),
        Some("pollVoteRestrictionReasonMembershipRequired") => tr("può votare solo chi è nella chat da più di un giorno"),
        _ => tr("in questo sondaggio non puoi votare"),
    };
    Some(Box::new(Sondaggio { scelte, votanti: n(p, "total_voter_count"), piu: b(p, "allows_multiple_answers"), cambia: b(p, "allows_revoting"), chiuso: b(p, "is_closed"), quiz, anonimo: b(p, "is_anonymous"), perche: perche.into() }))
}

/// Gli avvisi che Telegram scrive da solo nelle chat: come si dicono di se', e di un altro (dopo il suo nome).
fn servizio(c: &Object) -> Option<(String, String)> {
    let ha = |resto: &str| Some((trf!("Hai {}", resto), trf!("ha {}", resto)));
    match tipo(c) {
        "messagePinMessage" => ha(tr("fissato un messaggio")),
        "messageForumTopicCreated" => ha(&trf!("creato l'argomento «{}»", t(c, "name"))),
        "messageForumTopicEdited" => ha(tr("modificato l'argomento")),
        "messageForumTopicIsClosedToggled" => ha(if b(c, "is_closed") { tr("chiuso l'argomento") } else { tr("riaperto l'argomento") }),
        "messageBasicGroupChatCreate" | "messageSupergroupChatCreate" => ha(&trf!("creato «{}»", t(c, "title"))),
        "messageChatChangeTitle" => ha(&trf!("cambiato il nome in «{}»", t(c, "title"))),
        "messageChatChangePhoto" => ha(tr("cambiato la foto")),
        "messageChatDeletePhoto" => ha(tr("tolto la foto")),
        "messageChatSetMessageAutoDeleteTime" => ha(tr("cambiato l'eliminazione automatica dei messaggi")),
        "messageChatAddMembers" => ha(tr("aggiunto qualcuno al gruppo")),
        "messageChatDeleteMember" => ha(tr("tolto qualcuno, o lasciato il gruppo")),
        "messageChatJoinByLink" | "messageChatJoinByRequest" => Some((tr("Ora fai parte del gruppo").into(), tr("ora fa parte del gruppo").into())),
        "messageVideoChatStarted" => ha(tr("avviato una videochat")),
        "messageScreenshotTaken" => ha(tr("fatto una schermata della chat")),
        "messageContactRegistered" => Some((tr("Ora sei su Telegram").into(), tr("ora è su Telegram").into())),
        _ => None,
    }
}

impl Messaggio {
    /// Una riga per l'elenco: il testo, o il tipo fra parentesi quadre.
    pub fn in_breve(&self) -> String {
        let testo = self.testo.split_whitespace().collect::<Vec<_>>().join(" ");
        match (self.tipo.as_str(), testo.is_empty()) {
            ("testo" | "servizio", _) => testo,
            (tipo, true) => format!("[{}]", tr(tipo)),
            (tipo, false) => format!("[{}] {testo}", tr(tipo)),
        }
    }
}

impl Modello {
    pub fn nome_di(&self, mittente: Option<&Object>) -> String {
        let Some(m) = mittente else { return String::new() };
        match tipo(m) {
            "messageSenderUser" => self.persone.get(&n(m, "user_id")).map(|p| if p.nome.is_empty() { tr("Account eliminato").into() } else { p.nome.clone() }),
            _ => self.chat.get(&n(m, "chat_id")).map(|c| c.titolo.clone()),
        }.unwrap_or_default()
    }

    pub fn messaggio(&self, o: &Object) -> Messaggio {
        let (tipo_, testo, file) = ogg(o, "content").map(contenuto).unwrap_or_default();
        let (id, chat, mio) = (n(o, "id"), n(o, "chat_id"), b(o, "is_outgoing"));
        let testo = match ogg(o, "content").and_then(servizio) { Some((io, _)) if mio => io, Some((_, altri)) => format!("{} {altri}", self.nome_di(ogg(o, "sender_id"))).trim().into(), None => testo };
        let argomento = ogg(o, "topic_id").filter(|a| tipo(a) == "messageTopicForum").map_or(0, |a| n(a, "forum_topic_id"));
        let letti = self.argomento_di(chat, argomento).map(|a| a.letti_da_loro).or(self.chat.get(&chat).map(|c| c.letti_da_loro)).unwrap_or(0);
        let stato = ogg(o, "sending_state").map(tipo).unwrap_or("");
        let reazioni = ogg(o, "interaction_info").and_then(|i| ogg(i, "reactions")).map(|r| lista(r, "reactions").iter().filter_map(Value::as_object)
            .filter_map(|r| Some((t(ogg(r, "type")?, "emoji").to_string(), n(r, "total_count"), b(r, "is_chosen"))))
            .filter(|r| !r.0.is_empty()).collect()).unwrap_or_default();
        Messaggio {
            id, chat, argomento, mio, autore: self.nome_di(ogg(o, "sender_id")), testo, tipo: tipo_, data: n(o, "date"), modificato: n(o, "edit_date") > 0, fissato: b(o, "is_pinned"),
            letto: mio && id <= letti,
            in_invio: stato == "messageSendingStatePending", fallito: stato == "messageSendingStateFailed",
            risponde_a: ogg(o, "reply_to").filter(|r| tipo(r) == "messageReplyToMessage").map(|r| n(r, "message_id")).filter(|i| *i != 0),
            reazioni, file, sondaggio: ogg(o, "content").and_then(sondaggio),
        }
    }

    /// Le chat dell'elenco principale, nell'ordine di Telegram: fissate in cima, poi dalla piu' recente.
    pub fn in_ordine(&self) -> Vec<&Chat> {
        let mut v: Vec<&Chat> = self.chat.values().filter(|c| c.ordine != 0).collect();
        v.sort_by_key(|c| std::cmp::Reverse((c.ordine, c.id)));
        v
    }

    pub fn archiviate(&self) -> Vec<&Chat> {
        let mut v: Vec<&Chat> = self.chat.values().filter(|c| c.archiviata()).collect();
        v.sort_by_key(|c| std::cmp::Reverse((c.ordine_archivio, c.id)));
        v
    }

    /// Se la chat sta nell'elenco o nell'archivio.
    pub fn in_elenco(&self, id: i64) -> bool { self.chat.get(&id).is_some_and(|c| c.ordine != 0 || c.ordine_archivio != 0) }

    /// Prima l'elenco principale, poi l'archivio.
    pub fn tutte(&self) -> Vec<&Chat> { [self.in_ordine(), self.archiviate()].concat() }

    pub fn e_forum(&self, c: &Chat) -> bool { c.genere == Genere::Gruppo && self.forum.contains(&c.altro) }

    /// Quanti non letti. Leggere un argomento non abbassa il conto che Telegram tiene per il gruppo intero: di un gruppo
    /// diviso contano quelli degli argomenti, appena si sanno.
    pub fn non_letti(&self, c: &Chat) -> i64 {
        match self.argomenti.get(&c.id).filter(|_| self.e_forum(c)) { Some(v) => v.iter().filter(|a| !a.nascosto).map(|a| a.non_letti).sum(), None => c.non_letti }
    }

    pub fn argomento_di(&self, chat: i64, id: i64) -> Option<&Argomento> { if id == 0 { None } else { self.argomenti.get(&chat)?.iter().find(|a| a.id == id) } }

    /// Un argomento come lo da' TDLib (`forumTopic`).
    pub fn argomento(&self, o: &Object) -> Argomento {
        let vuoto = Object::new();
        let i = ogg(o, "info").unwrap_or(&vuoto);
        Argomento {
            id: n(i, "forum_topic_id"), nome: t(i, "name").into(), chiuso: b(i, "is_closed"), nascosto: b(i, "is_hidden"), ordine: n(o, "order"), fissato: b(o, "is_pinned"), non_letti: n(o, "unread_count"),
            letti_da_me: n(o, "last_read_inbox_message_id"), letti_da_loro: n(o, "last_read_outbox_message_id"), muta: Self::muta(ogg(o, "notification_settings")),
            bozza: Self::bozza(ogg(o, "draft_message")), ultimo: ogg(o, "last_message").map(|m| self.messaggio(m)),
        }
    }

    pub fn metti_argomenti(&mut self, chat: i64, mut v: Vec<Argomento>) {
        v.sort_by_key(|a| std::cmp::Reverse((a.fissato, a.ordine)));
        self.vecchi.remove(&chat);
        if self.argomenti.get(&chat) != Some(&v) { self.argomenti.insert(chat, v); self.revisione += 1 }
    }

    pub fn argomento_muto(&self, c: &Chat, a: &Argomento) -> bool { a.muta.unwrap_or_else(|| self.e_muta(c)) }

    pub fn e_muta(&self, c: &Chat) -> bool {
        c.muta.unwrap_or(self.mute[match c.genere { Genere::Privata | Genere::Segreta => 0, Genere::Gruppo => 1, Genere::Canale => 2 }])
    }

    /// Cio' che sta sotto il nome: «online», quanti membri.
    pub fn sotto(&self, c: &Chat, adesso: i64) -> String {
        match c.genere {
            Genere::Privata | Genere::Segreta if c.altro == self.servizi[servizio_di(c.id)].io => tr("i tuoi messaggi salvati").into(),
            Genere::Privata | Genere::Segreta => match self.persone.get(&c.altro) {
                Some(p) if p.online_fino_a > adesso => "online".into(),
                Some(p) if p.visto > 0 => trf!("ultimo accesso {}", crate::ora::quando(p.visto, adesso)),
                _ => String::new(),
            },
            Genere::Gruppo | Genere::Canale => match (self.membri.get(&c.altro).copied().unwrap_or(0), c.genere) {
                (0, _) => String::new(),
                (1, Genere::Canale) => tr("1 iscritto").into(),
                (q, Genere::Canale) => trf!("{} iscritti", q),
                (1, _) => tr("1 membro").into(),
                (q, _) => trf!("{} membri", q),
            },
        }
    }

    fn posizioni(c: &mut Chat, v: &[Value]) {
        for p in v.iter().filter_map(Value::as_object) {
            match ogg(p, "list").map(tipo) {
                Some("chatListMain") => (c.ordine, c.fissata) = (n(p, "order"), b(p, "is_pinned")),
                Some("chatListArchive") => (c.ordine_archivio, c.fissata_archivio) = (n(p, "order"), b(p, "is_pinned")),
                _ => {}
            }
        }
    }

    fn foto(o: Option<&Object>) -> Option<Allegato> { allegato(o.and_then(|f| ogg(f, "small")), "") }

    fn bozza(o: Option<&Object>) -> String {
        o.and_then(|d| ogg(d, "content")).filter(|c| tipo(c) == "draftMessageContentText").map(|c| formattato(c, "text")).unwrap_or_default()
    }

    /// `None`: segue quella di serie.
    fn muta(o: Option<&Object>) -> Option<bool> { o.filter(|s| !b(s, "use_default_mute_for")).map(|s| n(s, "mute_for") > 0) }

    fn lasciato(&mut self, gruppo: &Object) {
        let anonimo = ogg(gruppo, "status").is_some_and(|s| b(s, "is_anonymous") || ogg(s, "rights").is_some_and(|r| b(r, "is_anonymous")));
        if anonimo { self.anonimi.insert(n(gruppo, "id")); } else { self.anonimi.remove(&n(gruppo, "id")); }
        let fuori = ogg(gruppo, "status").is_some_and(|s| ["chatMemberStatusLeft", "chatMemberStatusBanned"].contains(&tipo(s)) || (tipo(s) == "chatMemberStatusRestricted" && !b(s, "is_member")));
        if fuori { self.lasciati.insert(n(gruppo, "id")); } else { self.lasciati.remove(&n(gruppo, "id")); self.richiesti.remove(&n(gruppo, "id")); }
    }

    pub fn in_anonimo(&self, c: &Chat) -> bool { c.id < -1_000_000_000_000 && self.anonimi.contains(&c.altro) }

    /// Se qui si puo' mandare un sondaggio: "" no, "si", o "anonimo" dove si sceglie anche se i voti si vedono.
    pub fn sondaggi(&self, c: &Chat) -> &'static str {
        if servizio_di(c.id) == WHATSAPP { return "si" }
        match c.genere { _ if self.da_unirsi(c).is_some() => "", Genere::Gruppo => "anonimo", Genere::Canale => "si", _ => "" }
    }

    /// Un gruppo o un canale di Telegram che si legge da fuori: «si» se ci si puo' unire, «chiesto» se si aspetta un si'.
    pub fn da_unirsi(&self, c: &Chat) -> Option<&'static str> {
        (c.id < -1_000_000_000_000 && matches!(c.genere, Genere::Gruppo | Genere::Canale) && self.lasciati.contains(&c.altro)).then(|| if self.richiesti.contains(&c.altro) { "chiesto" } else { "si" })
    }

    /// Un gruppo o un canale in cui si e' ancora: si lascia. Il resto si elimina.
    pub fn si_lascia(&self, c: &Chat) -> bool { matches!(c.genere, Genere::Gruppo | Genere::Canale) && !self.lasciati.contains(&c.altro) }

    /// Via tutto cio' che e' di un servizio: l'altro non se ne accorge.
    fn dimentica(&mut self, quale: usize) {
        let resta = |id: &i64| servizio_di(*id) != quale;
        self.chat.retain(|id, _| resta(id));
        self.persone.retain(|id, _| resta(id));
        self.membri.retain(|id, _| resta(id));
        self.lasciati.retain(resta);
        self.cercate.retain(resta);
        self.richiesti.retain(resta);
        if quale == TELEGRAM { self.forum.clear(); self.argomenti.clear(); self.vecchi.clear(); self.mute = [false; 3] }
        self.servizi[quale] = Servizio::default();
    }

    /// Cambia il modello con una novita' di un servizio. Da' il messaggio arrivato, se merita un avviso.
    pub fn applica(&mut self, quale: usize, o: &Object) -> Option<Messaggio> {
        let id = n(o, "chat_id");
        let mut avviso = None;
        if matches!(tipo(o), "updateMessageIsPinned" | "updateMessageContent") || (tipo(o) == "updateDeleteMessages" && b(o, "is_permanent")) {
            self.fissati_giro += 1;
            self.fissati.retain(|k, _| k.0 != id);
        }
        match tipo(o) {
            "updateAuthorizationState" => {
                let s = ogg(o, "authorization_state")?;
                let accesso = match tipo(s) {
                    "authorizationStateWaitTdlibParameters" => Accesso::Parametri,
                    "authorizationStateWaitPhoneNumber" => Accesso::Telefono,
                    "authorizationStateWaitCode" => Accesso::Codice,
                    "authorizationStateWaitPassword" => { self.servizi[quale].suggerimento = t(s, "password_hint").into(); Accesso::Password }
                    "authorizationStateWaitOtherDeviceConfirmation" => {
                        (self.servizi[quale].codice, self.servizi[quale].suggerimento) = (t(s, "link").into(), t(s, "testo").into());
                        Accesso::Qr
                    }
                    "authorizationStateAltro" => Accesso::Altro(t(s, "testo").into()),
                    "authorizationStateReady" => Accesso::Pronto,
                    "authorizationStateLoggingOut" | "authorizationStateClosing" => Accesso::Uscita,
                    "authorizationStateClosed" => { self.dimentica(quale); Accesso::Chiuso }
                    "authorizationStateWaitRegistration" => Accesso::Altro("questo numero non ha un account: crealo dal telefono".into()),
                    "authorizationStateWaitEmailAddress" | "authorizationStateWaitEmailCode" => Accesso::Altro("Telegram chiede un'email: completa l'accesso dal telefono".into()),
                    _ => Accesso::Altro("Telegram chiede un passaggio che questa finestra non ha".into()),
                };
                if accesso != Accesso::Qr { self.servizi[quale].codice.clear() }
                self.servizi[quale].accesso = accesso;
            }
            "updateConnectionState" => self.servizi[quale].collegato = ogg(o, "state").map(tipo) == Some("connectionStateReady"),
            "updateOption" if t(o, "name") == "my_id" => self.servizi[quale].io = ogg(o, "value").map(|v| n(v, "value")).unwrap_or(0),
            "updateUser" => {
                let u = ogg(o, "user")?;
                let nome = format!("{} {}", t(u, "first_name"), t(u, "last_name")).trim().to_string();
                let p = self.persone.entry(n(u, "id")).or_default();
                let uguale = p.nome == nome;
                p.nome = nome;
                Self::stato_di(p, ogg(u, "status"));
                if uguale { return None }
            }
            "updateUserStatus" => {
                let chi = n(o, "user_id");
                Self::stato_di(self.persone.entry(chi).or_default(), ogg(o, "status"));
                // chi entra ed esce si vede solo nella sua chat: per gli altri la finestra non ha niente da ridisegnare
                if self.guardata != chi { return None }
            }
            "updateBasicGroup" => { let g = ogg(o, "basic_group")?; self.membri.insert(n(g, "id"), n(g, "member_count")); self.lasciato(g); }
            "updateSupergroup" => { 
                let g = ogg(o, "supergroup")?;
                self.membri.insert(n(g, "id"), n(g, "member_count"));
                self.lasciato(g);
                if b(g, "is_forum") { self.forum.insert(n(g, "id")); } else { self.forum.remove(&n(g, "id")); }
            }
            "updateScopeNotificationSettings" => {
                let quale = match ogg(o, "scope").map(tipo)? { "notificationSettingsScopePrivateChats" => 0, "notificationSettingsScopeGroupChats" => 1, _ => 2 };
                self.mute[quale] = ogg(o, "notification_settings").is_some_and(|s| n(s, "mute_for") > 0);
            }
            "updateNewChat" => {
                let c = ogg(o, "chat")?;
                let g = ogg(c, "type")?;
                let (genere, altro) = match tipo(g) {
                    "chatTypePrivate" => (Genere::Privata, n(g, "user_id")),
                    "chatTypeSecret" => (Genere::Segreta, n(g, "user_id")),
                    "chatTypeBasicGroup" => (Genere::Gruppo, n(g, "basic_group_id")),
                    _ => (if b(g, "is_channel") { Genere::Canale } else { Genere::Gruppo }, n(g, "supergroup_id")),
                };
                let mut nuova = Chat {
                    id: n(c, "id"), titolo: t(c, "title").into(), genere, altro, non_letti: n(c, "unread_count"), segnata: b(c, "is_marked_as_unread"),
                    letti_da_loro: n(c, "last_read_outbox_message_id"), letti_da_me: n(c, "last_read_inbox_message_id"),
                    foto: Self::foto(ogg(c, "photo")), bozza: Self::bozza(ogg(c, "draft_message")), muta: Self::muta(ogg(c, "notification_settings")), ..Chat::default()
                };
                Self::posizioni(&mut nuova, lista(c, "positions"));
                nuova.ultimo = ogg(c, "last_message").map(|m| self.messaggio(m));
                self.chat.insert(nuova.id, nuova);
            }
            "updateNewMessage" => {
                let m = self.messaggio(ogg(o, "message")?);
                // le chat aperte si riconoscono dai messaggi gia' letti; un messaggio vecchio, arrivato riaccendendo, non avvisa
                let a = self.argomento_di(m.chat, m.argomento);
                let avvisa = self.chat.get(&m.chat).is_some_and(|c| {
                    let (muta, letti) = a.map_or((self.e_muta(c), c.letti_da_me), |a| (self.argomento_muto(c, a), a.letti_da_me));
                    !m.mio && !muta && c.genere != Genere::Canale && m.id > letti
                });
                if let Some(v) = self.argomenti.get_mut(&m.chat) {
                    self.vecchi.insert(m.chat);
                    let cima = v.iter().map(|a| a.ordine).max().unwrap_or(0);
                    if let Some(a) = v.iter_mut().find(|a| a.id == m.argomento) {
                        if !m.mio && m.id > a.letti_da_me { a.non_letti += 1 }
                        (a.ultimo, a.ordine) = (Some(m.clone()), cima + 1);
                        v.sort_by_key(|a| std::cmp::Reverse((a.fissato, a.ordine)));
                    }
                }
                avviso = avvisa.then_some(m);
            }
            "updateForumTopicInfo" => {
                let i = ogg(o, "info")?;
                let chat = n(i, "chat_id");
                let v = self.argomenti.get_mut(&chat)?;
                match v.iter_mut().find(|a| a.id == n(i, "forum_topic_id")) {
                    Some(a) => (a.nome, a.chiuso, a.nascosto) = (t(i, "name").into(), b(i, "is_closed"), b(i, "is_hidden")),
                    None => { self.vecchi.insert(chat); }
                }
            }
            "updateForumTopic" => {
                let v = self.argomenti.get_mut(&id)?;
                self.vecchi.insert(id);
                if let Some(a) = v.iter_mut().find(|a| a.id == n(o, "forum_topic_id")) {
                    (a.fissato, a.letti_da_me, a.letti_da_loro) = (b(o, "is_pinned"), n(o, "last_read_inbox_message_id"), n(o, "last_read_outbox_message_id"));
                    (a.muta, a.bozza) = (Self::muta(ogg(o, "notification_settings")), Self::bozza(ogg(o, "draft_message")));
                    if a.ultimo.as_ref().is_none_or(|u| u.id <= a.letti_da_me) { a.non_letti = 0 }
                }
            }
            "updateMessageContent" | "updateMessageEdited" | "updateMessageInteractionInfo" | "updateMessageIsPinned" | "updateDeleteMessages" | "updateMessageSendSucceeded" | "updateMessageSendFailed" => {
                if tipo(o) != "updateMessageInteractionInfo" && self.argomenti.contains_key(&id) { self.vecchi.insert(id); }
                if tipo(o) == "updateMessageContent" {
                    if let (Some(u), Some(c)) = (self.chat.get_mut(&id).and_then(|c| c.ultimo.as_mut()).filter(|u| u.id == n(o, "message_id")), ogg(o, "new_content")) {
                        (u.tipo, u.testo, u.file) = contenuto(c);
                    }
                }
            }
            // dice solo quale sondaggio e' cambiato, non dove: chi guarda una chat la rilegge
            "updatePoll" => if self.guardata == 0 { return None },
            "updateFile" => {
                let f = allegato(ogg(o, "file"), "")?;
                if f.percorso.is_none() && f.percento.is_none() { return None }
                for c in self.chat.values_mut().filter_map(|c| c.foto.as_mut()).filter(|x| x.id == f.id && f.percorso.is_some()) { c.percorso = f.percorso.clone() }
            }
            nome => {
                let ultimo = (nome == "updateChatLastMessage").then(|| ogg(o, "last_message").map(|m| self.messaggio(m)));
                if nome == "updateChatReadInbox" && self.argomenti.contains_key(&id) { self.vecchi.insert(id); }
                let c = self.chat.get_mut(&id)?;
                match nome {
                    "updateChatPhoto" => c.foto = Self::foto(ogg(o, "photo")),
                    "updateChatTitle" => c.titolo = t(o, "title").into(),
                    "updateChatLastMessage" => { c.ultimo = ultimo.flatten(); Self::posizioni(c, lista(o, "positions")); }
                    "updateChatPosition" => Self::posizioni(c, std::slice::from_ref(o.get("position")?)),
                    "updateChatReadInbox" => { c.non_letti = n(o, "unread_count"); c.letti_da_me = n(o, "last_read_inbox_message_id"); }
                    "updateChatReadOutbox" => {
                        c.letti_da_loro = n(o, "last_read_outbox_message_id");
                        let fino = c.letti_da_loro;
                        if let Some(u) = c.ultimo.as_mut() { u.letto = u.mio && u.id <= fino }
                    }
                    "updateChatIsMarkedAsUnread" => c.segnata = b(o, "is_marked_as_unread"),
                    "updateChatNotificationSettings" => c.muta = Self::muta(ogg(o, "notification_settings")),
                    "updateChatDraftMessage" => { c.bozza = Self::bozza(ogg(o, "draft_message")); Self::posizioni(c, lista(o, "positions")); }
                    _ => return None,
                }
            }
        }
        self.revisione += 1;
        avviso
    }

    fn stato_di(p: &mut Persona, s: Option<&Object>) {
        let Some(s) = s else { return };
        (p.online_fino_a, p.visto) = match tipo(s) { "userStatusOnline" => (n(s, "expires"), 0), "userStatusOffline" => (0, n(s, "was_online")), _ => (0, 0) };
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::json;

    fn novita(m: &mut Modello, testo: &str) -> Option<Messaggio> {
        let Ok(Value::Object(o)) = json::parse(testo) else { panic!("non e' JSON: {testo}") };
        m.applica(TELEGRAM, &o)
    }

    fn con_una_chat() -> Modello {
        let mut m = Modello::default();
        novita(&mut m, r#"{"@type":"updateAuthorizationState","authorization_state":{"@type":"authorizationStateReady"}}"#);
        novita(&mut m, r#"{"@type":"updateUser","user":{"@type":"user","id":5,"first_name":"Sara","last_name":"Esempio","status":{"@type":"userStatusOnline","expires":1000}}}"#);
        novita(&mut m, r#"{"@type":"updateNewChat","chat":{"@type":"chat","id":5,"type":{"@type":"chatTypePrivate","user_id":5},"title":"Sara Esempio","positions":[],"unread_count":0,"last_read_inbox_message_id":10,"notification_settings":{"use_default_mute_for":true}}}"#);
        m
    }
    const ARRIVATO: &str = r#"{"@type":"updateNewMessage","message":{"@type":"message","id":11,"chat_id":5,"sender_id":{"@type":"messageSenderUser","user_id":5},"is_outgoing":false,"date":900,"content":{"@type":"messageText","text":{"@type":"formattedText","text":"ciao\ncome va?"}}}}"#;

    #[test]
    fn una_chat_entra_nell_elenco_con_la_posizione() {
        let mut m = con_una_chat();
        assert_eq!((m.servizi[TELEGRAM].accesso.clone(), m.in_ordine().len()), (Accesso::Pronto, 0));
        novita(&mut m, r#"{"@type":"updateChatPosition","chat_id":5,"position":{"@type":"chatPosition","list":{"@type":"chatListMain"},"order":"9221294784512000005","is_pinned":true}}"#);
        assert_eq!((m.in_ordine()[0].titolo.as_str(), m.in_ordine()[0].fissata), ("Sara Esempio", true));
        // l'archivio non e' l'elenco principale
        novita(&mut m, r#"{"@type":"updateChatPosition","chat_id":5,"position":{"@type":"chatPosition","list":{"@type":"chatListArchive"},"order":"0"}}"#);
        assert_eq!((m.in_ordine().len(), m.archiviate().len()), (1, 0));
        novita(&mut m, r#"{"@type":"updateChatPosition","chat_id":5,"position":{"@type":"chatPosition","list":{"@type":"chatListMain"},"order":"0"}}"#);
        novita(&mut m, r#"{"@type":"updateChatPosition","chat_id":5,"position":{"@type":"chatPosition","list":{"@type":"chatListArchive"},"order":"7","is_pinned":true}}"#);
        assert_eq!((m.in_ordine().len(), m.archiviate().len(), m.tutte().len(), m.chat[&5].in_cima()), (0, 1, 1, true));
        assert_eq!((m.sotto(&m.chat[&5], 500), m.sotto(&m.chat[&5], 2000)), ("online".into(), String::new()));
    }

    #[test]
    fn gli_avvisi_seguono_il_silenzio() {
        let mut m = con_una_chat();
        let a = novita(&mut m, ARRIVATO).expect("un avviso");
        assert_eq!((a.autore.as_str(), a.in_breve().as_str()), ("Sara Esempio", "ciao come va?"));
        novita(&mut m, r#"{"@type":"updateScopeNotificationSettings","scope":{"@type":"notificationSettingsScopePrivateChats"},"notification_settings":{"mute_for":99}}"#);
        assert!(novita(&mut m, ARRIVATO).is_none(), "silenziate di serie");
        novita(&mut m, r#"{"@type":"updateChatNotificationSettings","chat_id":5,"notification_settings":{"use_default_mute_for":false,"mute_for":0}}"#);
        assert!(novita(&mut m, ARRIVATO).is_some(), "la chat ha la sua scelta");
        novita(&mut m, r#"{"@type":"updateChatReadInbox","chat_id":5,"last_read_inbox_message_id":11,"unread_count":0}"#);
        assert!(novita(&mut m, ARRIVATO).is_none(), "gia' letto");
    }

    #[test]
    fn chi_entra_ed_esce_non_sveglia_la_finestra() {
        let mut m = con_una_chat();
        const STATO: &str = r#"{"@type":"updateUserStatus","user_id":5,"status":{"@type":"userStatusOffline","was_online":9}}"#;
        let prima = m.revisione;
        novita(&mut m, STATO);
        assert_eq!(m.revisione, prima);
        m.guardata = 5;
        novita(&mut m, STATO);
        assert_eq!(m.revisione, prima + 1);
    }

    #[test]
    fn gli_argomenti_di_un_gruppo() {
        let mut m = Modello::default();
        novita(&mut m, r#"{"@type":"updateSupergroup","supergroup":{"id":42,"member_count":3,"is_forum":true}}"#);
        novita(&mut m, r#"{"@type":"updateNewChat","chat":{"id":-9,"type":{"@type":"chatTypeSupergroup","supergroup_id":42,"is_channel":false},"title":"Corso","positions":[],"notification_settings":{"use_default_mute_for":true}}}"#);
        assert!(m.e_forum(&m.chat[&-9]));
        let nuovo = |id: i64, ordine: &str| { let Ok(Value::Object(o)) = json::parse(&format!(r#"{{"info":{{"chat_id":-9,"forum_topic_id":{id},"name":"A{id}"}},"order":"{ordine}"}}"#)) else { panic!() }; o };
        let v = vec![m.argomento(&nuovo(1, "10")), m.argomento(&nuovo(2, "20"))];
        m.metti_argomenti(-9, v);
        let ordine = |m: &Modello| m.argomenti[&-9].iter().map(|a| (a.id, a.non_letti)).collect::<Vec<_>>();
        assert_eq!(ordine(&m), [(2, 0), (1, 0)]);
        let arrivato = r#"{"@type":"updateNewMessage","message":{"id":50,"chat_id":-9,"topic_id":{"@type":"messageTopicForum","forum_topic_id":1},"date":9,"content":{"@type":"messageText","text":{"text":"ciao"}}}}"#;
        assert_eq!(novita(&mut m, arrivato).map(|a| a.argomento), Some(1));
        assert_eq!((ordine(&m), m.vecchi.contains(&-9)), (vec![(1, 1), (2, 0)], true), "sale in cima, da leggere, e si richiede");
        novita(&mut m, r#"{"@type":"updateForumTopic","chat_id":-9,"forum_topic_id":1,"last_read_inbox_message_id":50,"notification_settings":{"use_default_mute_for":false,"mute_for":9}}"#);
        assert_eq!(ordine(&m), [(1, 0), (2, 0)]);
        assert!(novita(&mut m, arrivato).is_none(), "argomento silenziato");
    }

    #[test]
    fn un_sondaggio_e_i_suoi_voti() {
        let mut m = con_una_chat();
        let Ok(Value::Object(o)) = json::parse(r#"{"@type":"message","id":12,"chat_id":5,"date":1,"content":{"@type":"messagePoll","poll":{"id":"7","question":{"text":"Quando?"},"options":[{"text":{"text":"Sabato"},"voter_count":1,"vote_percentage":25},{"text":{"text":"Domenica"},"voter_count":3,"vote_percentage":75,"is_chosen":true}],"option_order":[1,0],"total_voter_count":4,"allows_revoting":false,"type":{"@type":"pollTypeQuiz","correct_option_ids":[0]}}}}"#) else { panic!() };
        let s = m.messaggio(&o).sondaggio.unwrap();
        assert_eq!(s.scelte.iter().map(|x| (x.posto, x.testo.as_str(), x.voti, x.mia, x.giusta)).collect::<Vec<_>>(), [(1, "Domenica", 3, true, Some(false)), (0, "Sabato", 1, false, Some(true))]);
        assert!(s.quiz && s.votato() && !s.si_vota());
        assert!(Sondaggio { cambia: true, ..(*s).clone() }.si_vota() && !Sondaggio { cambia: true, chiuso: true, ..(*s).clone() }.si_vota());
        let prima = m.revisione;
        novita(&mut m, r#"{"@type":"updatePoll","poll":{"id":"7"}}"#);
        assert_eq!(m.revisione, prima);
        m.guardata = 5;
        novita(&mut m, r#"{"@type":"updatePoll","poll":{"id":"7"}}"#);
        assert_eq!(m.revisione, prima + 1);
    }

    #[test]
    fn foto_reazioni_e_uscita() {
        let mut m = con_una_chat();
        let Ok(Value::Object(o)) = json::parse(r#"{"@type":"message","id":12,"chat_id":5,"is_outgoing":true,"date":1,"edit_date":2,"sending_state":{"@type":"messageSendingStateFailed"},"reply_to":{"@type":"messageReplyToMessage","message_id":11},"interaction_info":{"reactions":{"reactions":[{"type":{"@type":"reactionTypeEmoji","emoji":"👍"},"total_count":2,"is_chosen":true}]}},"content":{"@type":"messagePhoto","caption":{"text":"il mare"},"photo":{"sizes":[{"width":90,"height":90,"photo":{"id":1,"size":5}},{"width":900,"height":900,"photo":{"id":2,"size":50,"local":{"path":"C:\\x.jpg","is_downloading_completed":true}}}]}}}"#) else { panic!() };
        let g = m.messaggio(&o);
        assert_eq!((g.in_breve().as_str(), g.fallito, g.modificato, g.risponde_a), ("[foto] il mare", true, true, Some(11)));
        assert_eq!(g.reazioni, [("👍".to_string(), 2, true)]);
        let f = g.file.unwrap();
        assert_eq!((f.id, f.percorso.as_deref()), (2, Some("C:\\x.jpg")));
        novita(&mut m, r#"{"@type":"updateAuthorizationState","authorization_state":{"@type":"authorizationStateClosed"}}"#);
        assert!(m.chat.is_empty() && m.servizi[TELEGRAM].accesso == Accesso::Chiuso);
    }
}
