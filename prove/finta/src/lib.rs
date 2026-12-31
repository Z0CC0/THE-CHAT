//! UN TELEGRAM FINTO, con le quattro funzioni di `td_json_client.h`: niente rete, persone inventate, tutto in memoria.
//! `api_id` 1 entra subito; con un altro serve l'accesso intero (codice 12345, password «segreta»).
//! Scrivendo «rispondimi» in una chat, arriva una risposta. Ogni richiesta finisce in `THECHAT_FINTA_LOG`.
use std::collections::VecDeque;
use std::ffi::{c_char, c_double, c_int, CStr, CString};
use std::io::Write;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

#[path = "../../../src/json.rs"]
#[allow(dead_code)]
mod json;
use json::{Object, Value};

struct M { id: i64, chat: i64, argomento: i64, da: i64, testo: String, data: i64, reazione: Option<String>, risponde: i64, fissato: bool }
struct Mondo { coda: VecDeque<String>, messaggi: Vec<M>, prossimo: i64, svegliato: bool, api: i64, ordine: i64, archiviate: Vec<i64>, scaricati: Vec<i64>, letti: Vec<(i64, i64)>, guasti: i64, voti: Vec<(i64, Vec<i64>)> }
static MONDO: Mutex<Mondo> = Mutex::new(Mondo { coda: VecDeque::new(), messaggi: Vec::new(), prossimo: 100 << 20, svegliato: false, api: 0, ordine: 1000, archiviate: Vec::new(), scaricati: Vec::new(), letti: Vec::new(), guasti: 0, voti: Vec::new() });
static SVEGLIA: Condvar = Condvar::new();
const IO: i64 = 1;
const PERSONE: [(i64, &str, &str); 5] = [(1, "Io", ""), (5, "Sara", "Esempio"), (6, "Paolo", "Finto"), (7, "Marta", "Prova"), (8, "Luca", "Archiviato")];
const GRUPPO: i64 = -1000000000042;
/// Un gruppo diviso in argomenti: (id, nome).
const FORUM: i64 = -1000000000043;
const ARGOMENTI: [(i64, &str); 3] = [(1, "Generale"), (2, "Compiti"), (3, "Gite")];
/// I contatti (id, nome, cognome, @nome): Tino non ha ancora una chat.
const RUBRICA: [(i64, &str, &str, &str); 3] = [(5, "Sara", "Esempio", "saraesempio"), (7, "Marta", "Prova", ""), (20, "Tino", "Rubrica", "")];
const CANALE: i64 = -1000000000044;
/// Un gruppo in cui decide chi lo amministra.
const CHIUSO: i64 = -1000000000045;
const CHAT: [(i64, &str); 6] = [(GRUPPO, "Gruppo Prova"), (5, "Sara Esempio"), (6, "Paolo Finto"), (7, "Marta Prova"), (FORUM, "Gruppo Argomenti"), (8, "Luca Archiviato")];

/// Con `THECHAT_FINTA_INGLESE` le chat inventate parlano inglese: per le schermate del README.
const INGLESE: [(&str, &str); 27] = [("Quanto è alto il monte?", "How high is the mountain?"), ("Sì, si parte alle 9. Ci troviamo davanti alla stazione, poi facciamo colazione e prendiamo la strada del lago, che di domenica è più libera.", "Yes, we leave at 9. We meet outside the station, have breakfast and take the lake road: it is quieter on Sundays."),
    ("Avete visto il programma di domani?", "Have you seen the plan for tomorrow?"), ("Io porto la macchina", "I'll bring the car"), ("Ho sistemato la bici", "I fixed the bike"), ("Domenica giro?", "Ride on Sunday?"), ("Ciao, hai finito?", "Hi, are you done?"),
    ("Sì! Mi passi l'indirizzo?", "Yes! What's the address?"), ("Biglietti fatti", "Tickets booked"), ("Il lago", "The lake"), ("Li correggiamo domani", "We'll check them tomorrow"), ("Esercizi a pagina 40", "Exercises on page 40"), ("Benvenuti", "Welcome"), ("Ci sentiamo a gennaio", "Talk to you in January"),
    ("Gruppo Prova", "Weekend"), ("Gruppo Argomenti", "Study group"), ("Generale", "General"), ("Compiti", "Homework"), ("Gite", "Trips"), ("Che giorno?", "Which day?"), ("Cosa porti?", "What will you bring?"), ("Sabato", "Saturday"), ("Domenica", "Sunday"), ("Lunedì", "Monday"), ("Pane", "Bread"), ("Vino", "Wine"), ("Dolce", "Cake")];

fn o(t: &str) -> Object { Object::new().with("@type", t) }
fn n(r: &Object, k: &str) -> i64 { r.get(k).and_then(Value::as_integer).unwrap_or(0) }
fn dentro<'a>(r: &'a Object, via: &[&str]) -> Option<&'a Value> {
    let (ultimo, prima) = via.split_last()?;
    prima.iter().try_fold(r, |r, k| r.get(k)?.as_object())?.get(ultimo)
}
fn testo(t: &str) -> Object { o("formattedText").with("text", t).with("entities", Vec::<Value>::new()) }
/// Un file gia' scaricato, se la prova ne da' uno.
fn foto() -> Option<Object> { std::env::var("THECHAT_FINTA_FOTO").ok().map(|p| o("file").with("id", 9i64).with("size", 1000i64).with("local", o("localFile").with("path", p).with("is_downloading_completed", true))) }
/// L'immagine minuscola che Telegram mette dentro il messaggio.
const MINI: &str = "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDABQODxIPDRQSEBIXFRQYHjIhHhwcHj0sLiQySUBMS0dARkVQWnNiUFVtVkVGZIhlbXd7gYKBTmCNl4x9lnN+gXz/2wBDARUXFx4aHjshITt8U0ZTfHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHx8fHz/wAARCAAZACgDASIAAhEBAxEB/8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/9oADAMBAAIRAxEAPwCiq1Kq0KtSKtdzRzSgCrUqrQq1Kq1k0YygCrRUqrRWbRi4FFVqRVpq1KtdjR60oocq1Kq01akWsmYSihyrRT1orNoycUf/2Q==";
fn mini() -> Object { o("minithumbnail").with("width", 40i64).with("height", 25i64).with("data", MINI) }
fn adesso() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64 }

/// Gli sticker: i file, in `THECHAT_FINTA_STICKER`, e il loro formato.
const STICKER: i64 = 30;
const FORME: [(&str, &str); 4] = [("fermo.webp", "stickerFormatWebp"), ("animato.webp", "stickerFormatWebp"), ("disegno.tgs", "stickerFormatTgs"), ("video.webm", "stickerFormatWebm")];
fn sticker(scaricati: &[i64], id: i64) -> Object {
    o("sticker").with("id", id.to_string()).with("width", 512i64).with("height", 512i64).with("emoji", "🙂").with("format", o(FORME[(id - STICKER) as usize % 4].1)).with("sticker", file(scaricati, id, "STICKER", 20_000))
}

/// Un file che si scarica quando lo si chiede; il 13 resta a meta'. La prova dice dov'e' con `THECHAT_FINTA_<nome>`.
fn file(scaricati: &[i64], id: i64, nome: &str, byte: i64) -> Object {
    let l = match std::env::var(format!("THECHAT_FINTA_{nome}")).map(|p| if id >= STICKER { format!("{p}/{}", FORME[(id - STICKER) as usize % 4].0) } else { p }) {
        Ok(p) if scaricati.contains(&id) => o("localFile").with("path", p).with("is_downloading_completed", true),
        _ if id == 13 && scaricati.contains(&id) => o("localFile").with("path", "").with("is_downloading_active", true).with("downloaded_size", byte * 2 / 5),
        _ => o("localFile").with("path", ""),
    };
    o("file").with("id", id).with("size", byte).with("local", l)
}

impl Mondo {
    fn di(&mut self, x: Object) {
        let mut t = json::compact(&x.into());
        if std::env::var_os("THECHAT_FINTA_INGLESE").is_some() { for (it, en) in INGLESE { t = t.replace(it, en) } }
        self.coda.push_back(t);
        SVEGLIA.notify_all()
    }
    fn stato(&mut self, s: &str) { self.di(o("updateAuthorizationState").with("authorization_state", o(s).with("password_hint", "il solito"))) }
    fn contenuto(&self, m: &M) -> Object {
        let misure = |x: Object| x.with("width", 480i64).with("height", 270i64);
        let ferma = || foto().map(|f| o("thumbnail").with("format", o("thumbnailFormatJpeg")).with("file", f));
        match m.testo.as_str() {
            // una foto che c'e' solo dopo averla chiesta
            "Il mare" => o("messagePhoto").with("caption", testo(&m.testo)).with("photo", o("photo").with("minithumbnail", mini()).with("sizes", vec![o("photoSize").with("width", 800i64).with("height", 500i64).with("photo", file(&self.scaricati, 15, "MARE", 310_000))])),
            "Il gatto" => o("messageAnimation").with("caption", testo("")).with("animation", misure(o("animation")).with("file_name", "gatto.mp4").with("thumbnail", ferma()).with("animation", file(&self.scaricati, 11, "GIF", 90_000))),
            v if v.starts_with("sondaggio|") => {
                // sondaggio|cosa ne dice Telegram|domanda|scelte
                let p: Vec<&str> = v.split('|').collect();
                let ha = |x: &str| p[1].contains(x);
                let miei = self.voti.iter().find(|x| x.0 == m.id).map(|x| x.1.clone()).unwrap_or_default();
                let conta = !miei.is_empty() || ha("chiuso");
                // gli altri: due voti alla prima scelta, uno alla seconda
                let voti: Vec<i64> = p[3].split(';').enumerate().map(|(i, _)| [2i64, 1].get(i).copied().unwrap_or(0) + miei.contains(&(i as i64)) as i64).collect();
                let tutti = 3 + !miei.is_empty() as i64;
                let genere = if ha("quiz") { o("pollTypeQuiz").with("correct_option_ids", if conta { vec![1i64] } else { vec![] }) } else { o("pollTypeRegular") };
                o("messagePoll").with("can_add_option", false).with("poll", o("poll").with("id", m.id.to_string()).with("question", testo(p[2])).with("type", genere).with("total_voter_count", tutti)
                    .with("allows_multiple_answers", ha("piu")).with("allows_revoting", !ha("quiz")).with("is_closed", ha("chiuso")).with("is_anonymous", !ha("palese")).with("option_order", if ha("mescolato") { vec![2i64, 0, 1] } else { vec![] })
                    .with("vote_restriction_reason", if ha("chiuso") { o("pollVoteRestrictionReasonClosed").into() } else { Value::Null })
                    .with("options", p[3].split(';').enumerate().map(|(i, t)| o("pollOption").with("id", i.to_string()).with("text", testo(t)).with("voter_count", if conta { voti[i] } else { 0 }).with("vote_percentage", if conta { voti[i] * 100 / tutti } else { 0 }).with("is_chosen", miei.contains(&(i as i64)))).collect::<Vec<_>>()))
            }
            "\u{1}fissa" => o("messagePinMessage").with("message_id", 0i64),
            "Il vocale" => o("messageVoiceNote").with("caption", testo("")).with("voice_note", o("voiceNote").with("duration", 3i64).with("voice", file(&self.scaricati, 16, "VOCE", 12_000))),
            // uno mandato: il file e' quello di chi l'ha mandato
            v if v.starts_with("sticker|") => o("messageSticker").with("sticker", sticker(&self.scaricati, v[8..].parse().unwrap())),
            v if v.starts_with("vocale|") => { let p: Vec<&str> = v.split('|').collect(); o("messageVoiceNote").with("caption", testo("")).with("voice_note", o("voiceNote").with("duration", p[1].parse::<i64>().unwrap_or(0)).with("voice", o("file").with("id", 17i64).with("size", 5000i64).with("local", o("localFile").with("path", p[2]).with("is_downloading_completed", true)))) }
            "Il programma della gita" => o("messageDocument").with("caption", testo(&m.testo)).with("document", o("document").with("file_name", "programma gita.pdf").with("document", file(&self.scaricati, 12, "DOC", 245_760))),
            "Il backup" => o("messageDocument").with("caption", testo("")).with("document", o("document").with("file_name", "backup.zip").with("document", file(&self.scaricati, 13, "MAI", 52_428_800))),
            "Il tramonto" => o("messageVideo").with("caption", testo(&m.testo)).with("video", misure(o("video")).with("file_name", "tramonto.mp4").with("minithumbnail", mini()).with("thumbnail", ferma()).with("video", file(&self.scaricati, 14, "GIF", 9_000_000))),
            _ => match foto() { Some(f) if m.testo == "Il lago" => o("messagePhoto").with("caption", testo(&m.testo)).with("photo", o("photo").with("sizes", vec![o("photoSize").with("width", 800i64).with("height", 500i64).with("photo", f)])), _ => o("messageText").with("text", testo(&m.testo)) },
        }
    }
    fn argomento(&self, (id, nome): (i64, &str)) -> Object {
        let letti = self.letti.iter().rev().find(|x| x.0 == id).map_or(0, |x| x.1);
        let suoi = || self.messaggi.iter().filter(|m| m.chat == FORUM && m.argomento == id);
        o("forumTopic").with("info", o("forumTopicInfo").with("chat_id", FORUM).with("forum_topic_id", id).with("name", nome).with("is_general", id == 1)).with("last_message", suoi().last().map(|m| self.forma(m)))
            .with("order", suoi().last().map_or(0, |m| m.id).to_string()).with("unread_count", suoi().filter(|m| (m.da != IO || m.testo == "\u{1}fissa") && m.id > letti).count()).with("last_read_inbox_message_id", letti)
            .with("notification_settings", o("chatNotificationSettings").with("use_default_mute_for", true))
    }
    fn forma(&self, m: &M) -> Object {
        let r = o("message").with("id", m.id).with("chat_id", m.chat).with("sender_id", o("messageSenderUser").with("user_id", m.da)).with("is_outgoing", m.da == IO).with("date", m.data).with("is_pinned", m.fissato)
            .with("content", self.contenuto(m));
        let r = if m.argomento != 0 { r.with("topic_id", o("messageTopicForum").with("forum_topic_id", m.argomento)) } else { r };
        let r = if m.risponde != 0 { r.with("reply_to", o("messageReplyToMessage").with("chat_id", m.chat).with("message_id", m.risponde)) } else { r };
        match &m.reazione { None => r, Some(e) => r.with("interaction_info", o("messageInteractionInfo").with("reactions", o("messageReactions").with("reactions", vec![o("messageReaction").with("type", o("reactionTypeEmoji").with("emoji", e)).with("total_count", 1i64).with("is_chosen", true)]))) }
    }
    /// Una chat che non sta in nessun elenco: Telegram la dice solo a chi la trova.
    fn fuori(&mut self, id: i64) -> Object {
        let (titolo, genere) = match id { 21 => ("Vera Lontana", o("chatTypePrivate").with("user_id", id)), 23 => ("Nora Numero", o("chatTypePrivate").with("user_id", id)), CANALE => ("Veramente Notizie", o("chatTypeSupergroup").with("supergroup_id", 44i64).with("is_channel", true)), CHIUSO => ("Pescatori Veri", o("chatTypeSupergroup").with("supergroup_id", 45i64).with("is_channel", false)), _ => ("Tino Rubrica", o("chatTypePrivate").with("user_id", id)) };
        if id < 0 && !self.messaggi.iter().any(|m| m.chat == id) { self.di(o("updateSupergroup").with("supergroup", o("supergroup").with("id", -1000000000000 - id).with("member_count", 900i64).with("status", o("chatMemberStatusLeft")))) }
        let c = o("chat").with("id", id).with("type", genere).with("title", titolo).with("positions", Vec::<Value>::new()).with("notification_settings", o("chatNotificationSettings").with("use_default_mute_for", true));
        if self.messaggi.iter().any(|m| m.chat == id) { return c }
        self.di(o("updateNewChat").with("chat", c.clone()));
        if id == CANALE { self.nuovo(CANALE, 0, CANALE, "Prima notizia", adesso() - 600, 0); }
        c
    }
    fn posizione(&self, chat: i64, ordine: i64, fissata: bool) -> Object { o("chatPosition").with("list", o(if self.archiviate.contains(&chat) { "chatListArchive" } else { "chatListMain" })).with("order", ordine.to_string()).with("is_pinned", fissata) }
    fn sparisci(&mut self, chat: i64) { for l in ["chatListMain", "chatListArchive"] { self.di(o("updateChatPosition").with("chat_id", chat).with("position", o("chatPosition").with("list", o(l)).with("order", "0"))) } }
    fn nuovo(&mut self, chat: i64, argomento: i64, da: i64, t: &str, data: i64, risponde: i64) -> i64 {
        self.prossimo += 1 << 20;
        self.messaggi.push(M { id: self.prossimo, chat, argomento, da, testo: t.into(), data, reazione: None, risponde, fissato: false });
        self.prossimo
    }
    fn ultimo(&mut self, chat: i64) {
        self.ordine += 1;
        let u = self.messaggi.iter().rev().find(|m| m.chat == chat).map(|m| self.forma(m));
        let p = self.posizione(chat, self.ordine, false);
        self.di(o("updateChatLastMessage").with("chat_id", chat).with("last_message", u.map_or(Value::Null, Into::into)).with("positions", vec![p]));
    }
    fn dentro(&mut self) {
        self.stato("authorizationStateReady");
        self.di(o("updateConnectionState").with("state", o("connectionStateReady")));
        self.di(o("updateOption").with("name", "my_id").with("value", o("optionValueInteger").with("value", "1")));
        for (id, nome, cognome) in PERSONE {
            let s = if id == 5 { o("userStatusOnline").with("expires", adesso() + 9999) } else { o("userStatusOffline").with("was_online", adesso() - 90000) };
            self.di(o("updateUser").with("user", o("user").with("id", id).with("first_name", nome).with("last_name", cognome).with("status", s)));
        }
        self.di(o("updateSupergroup").with("supergroup", o("supergroup").with("id", 42i64).with("member_count", 4i64)));
        self.di(o("updateSupergroup").with("supergroup", o("supergroup").with("id", 43i64).with("member_count", 12i64).with("is_forum", true)));
        self.archiviate = vec![8];
        for (i, (id, titolo)) in CHAT.into_iter().enumerate() {
            let genere = if id < 0 { o("chatTypeSupergroup").with("supergroup_id", if id == FORUM { 43i64 } else { 42 }).with("is_channel", false) } else { o("chatTypePrivate").with("user_id", id) };
            let p = self.posizione(id, 900 - i as i64, false);
            self.di(o("updateNewChat").with("chat", o("chat").with("id", id).with("type", genere).with("title", titolo).with("photo", foto().filter(|_| id == 7).map_or(Value::Null, |f| o("chatPhotoInfo").with("small", f).into())).with("positions", vec![p]).with("unread_count", 0i64)
                .with("notification_settings", o("chatNotificationSettings").with("use_default_mute_for", true))));
        }
        let d = adesso();
        for (chat, da, t, fa) in [(7, 7, "Biglietti fatti", 90000), (7, 7, "Il lago", 89000), (6, 6, "Ho sistemato la bici", 7300), (6, 6, "Domenica giro?", 7200), (5, 1, "Ciao, hai finito?", 3700), (5, 5, "Sì! Mi passi l'indirizzo?", 3600),
            (GRUPPO, 5, "Avete visto il programma di domani?", 900), (GRUPPO, 6, "Sì, si parte alle 9. Ci troviamo davanti alla stazione, poi facciamo colazione e prendiamo la strada del lago, che di domenica è più libera.", 600), (GRUPPO, 1, "Io porto la macchina", 300)] {
            self.nuovo(chat, 0, da, t, d - fa, 0);
        }
        if std::env::var_os("THECHAT_FINTA_SONDAGGI").is_some() {
            for t in ["sondaggio|chiuso|Si va?|Sì;No", "sondaggio|quiz|Quanto è alto il monte?|2000 m;2600 m;3100 m", "sondaggio|palese piu|Cosa porti?|Pane;Vino;Dolce", "sondaggio|mescolato|Che giorno?|Sabato;Domenica;Lunedì"] { self.nuovo(7, 0, 7, t, d - 1000, 0); }
        }
        self.nuovo(8, 0, 8, "Ci sentiamo a gennaio", d - 900_000, 0);
        for (argomento, da, t, fa) in [(1, 5, "Benvenuti", 95000), (3, 7, "Il gatto", 94000), (3, 7, "Il tramonto", 93500), (3, 5, "Il programma della gita", 93000), (3, 6, "Il backup", 92800), (2, 6, "Esercizi a pagina 40", 92000), (2, 5, "Li correggiamo domani", 91500)] {
            self.nuovo(FORUM, argomento, da, t, d - fa, 0);
        }
        self.letti = vec![(1, self.prossimo), (3, self.prossimo)];
        for (id, _) in CHAT.into_iter().rev() { self.ultimo(id) }
        for (id, quanti) in [(5i64, 1), (6, 2), (FORUM, 2)] { self.di(o("updateChatReadInbox").with("chat_id", id).with("last_read_inbox_message_id", 0i64).with("unread_count", quanti as i64)) }
        self.di(o("updateChatReadOutbox").with("chat_id", 5i64).with("last_read_outbox_message_id", self.prossimo));
    }

    fn rispondi(&mut self, r: &Object) -> Result<Object, (i64, &'static str)> {
        // la storia arriva dopo un po', come dalla rete: si vede cosa c'e' prima e cosa dopo
        if r.get("@type").and_then(Value::as_str) == Some("getChatHistory") && n(r, "from_message_id") != 0 {
            // solo la prima di una fila: il motore ne fa molte di seguito
            static ULTIMA: Mutex<Option<std::time::Instant>> = Mutex::new(None);
            let mut ultima = ULTIMA.lock().unwrap();
            let ms = std::env::var("THECHAT_FINTA_LENTA").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
            if ultima.is_none_or(|x| x.elapsed().as_millis() > 50) { std::thread::sleep(std::time::Duration::from_millis(ms)) }
            *ultima = Some(std::time::Instant::now());
        }
        let tipo = r.get("@type").and_then(Value::as_str).unwrap_or("").to_string();
        let (chat, mid) = (n(r, "chat_id"), n(r, "message_id"));
        let ok = || Ok(o("ok"));
        let trovato = self.messaggi.iter().position(|m| m.chat == chat && m.id == mid);
        let elenco = |v: Vec<Object>| Ok(o("messages").with("total_count", v.len()).with("messages", v));
        match tipo.as_str() {
            "setTdlibParameters" => { self.api = n(r, "api_id"); if self.api == 1 { self.dentro() } else { self.stato("authorizationStateWaitPhoneNumber") } ok() }
            "setAuthenticationPhoneNumber" => if r.get("phone_number").and_then(Value::as_str).is_some_and(|x| x.starts_with('+')) { self.stato("authorizationStateWaitCode"); ok() } else { Err((400, "PHONE_NUMBER_INVALID")) },
            "checkAuthenticationCode" => if r.get("code").and_then(Value::as_str) == Some("12345") { self.stato("authorizationStateWaitPassword"); ok() } else { Err((400, "PHONE_CODE_INVALID")) },
            "checkAuthenticationPassword" => if r.get("password").and_then(Value::as_str) == Some("segreta") { self.dentro(); ok() } else { Err((400, "PASSWORD_HASH_INVALID")) },
            "logOut" | "close" => { self.svegliato = false; self.stato("authorizationStateClosed"); ok() }
            "getOption" => Ok(o("optionValueString").with("value", "finta")),
            "loadChats" => Err((404, "Not Found")),
            // un offset negativo chiede anche i messaggi dopo: ne da' tre per volta
            "getChatHistory" | "getForumTopicHistory" if n(r, "offset") < 0 => {
                let (da, a) = (n(r, "from_message_id"), n(r, "forum_topic_id"));
                let mut v: Vec<_> = self.messaggi.iter().filter(|m| m.chat == chat && (a == 0 || m.argomento == a) && m.id >= da).take(4).map(|m| self.forma(m)).collect();
                v.reverse();
                elenco(v)
            }
            // chi e' LENTO la prima volta non risponde in tempo
            "getChatHistory" if chat == GRUPPO && std::env::var_os("THECHAT_FINTA_GUASTO").is_some() && n(r, "from_message_id") != 0 && { self.guasti += 1; self.guasti == 3 } => Err((500, "Request aborted")),
            "getMessageAvailableReactions" => {
                let v: &[&str] = if chat == GRUPPO { &[] } else if chat == FORUM { &["🎉", "👍", "⚡"] } else { &["👍", "👎", "❤", "🔥", "🥰", "👏", "😁", "🤔", "😢", "🎉"] };
                Ok(o("availableReactions").with("top_reactions", v.iter().map(|e| o("availableReaction").with("type", o("reactionTypeEmoji").with("emoji", *e)).with("needs_premium", false)).collect::<Vec<_>>()).with("recent_reactions", Vec::<Value>::new()).with("popular_reactions", Vec::<Value>::new())
                    .with("unavailability_reason", if chat == GRUPPO { o("reactionUnavailabilityReasonRestricted").into() } else { Value::Null }))
            }
            "getChatHistory" => {
                let da = n(r, "from_message_id");
                elenco(self.messaggi.iter().rev().filter(|m| m.chat == chat && (da == 0 || m.id < da)).take(n(r, "limit").min(3) as usize).map(|m| self.forma(m)).collect())
            }
            "getForumTopicHistory" => {
                let da = n(r, "from_message_id");
                elenco(self.messaggi.iter().rev().filter(|m| m.chat == chat && m.argomento == n(r, "forum_topic_id") && (da == 0 || m.id < da)).take(n(r, "limit").min(3) as usize).map(|m| self.forma(m)).collect())
            }
            // due per pagina, per provare che si chieda anche il resto
            "getForumTopics" if chat == FORUM => {
                let da = ARGOMENTI.iter().position(|a| a.0 == n(r, "offset_forum_topic_id")).map_or(0, |i| i + 1);
                let v: Vec<_> = ARGOMENTI[da..].iter().take(2).map(|a| self.argomento(*a)).collect();
                Ok(o("forumTopics").with("total_count", ARGOMENTI.len()).with("next_offset_forum_topic_id", ARGOMENTI.get(da + 1).map_or(0, |a| a.0)).with("topics", v))
            }
            "getForumTopic" => ARGOMENTI.iter().find(|a| chat == FORUM && a.0 == n(r, "forum_topic_id")).map(|a| self.argomento(*a)).ok_or((400, "Topic not found")),
            "addChatToList" => {
                self.archiviate.retain(|c| *c != chat);
                if dentro(r, &["chat_list", "@type"]).and_then(Value::as_str) == Some("chatListArchive") { self.archiviate.push(chat) }
                let altra = if self.archiviate.contains(&chat) { "chatListMain" } else { "chatListArchive" };
                self.di(o("updateChatPosition").with("chat_id", chat).with("position", o("chatPosition").with("list", o(altra)).with("order", "0")));
                self.ordine += 1;
                let p = self.posizione(chat, self.ordine, false);
                self.di(o("updateChatPosition").with("chat_id", chat).with("position", p)); ok()
            }
            "downloadFile" => {
                let f = n(r, "file_id");
                self.scaricati.push(f);
                let nome = match f { 11 | 14 => "GIF", 12 => "DOC", 15 => "MARE", 16 => "VOCE", STICKER.. => "STICKER", _ => "MAI" };
                let f = file(&self.scaricati, f, nome, 90_000);
                self.di(o("updateFile").with("file", f.clone())); Ok(f)
            }
            "getRecentStickers" => Ok(o("stickers").with("stickers", [31, 30].map(|i| sticker(&self.scaricati, i)).to_vec())),
            "getFavoriteStickers" => Ok(o("stickers").with("stickers", vec![sticker(&self.scaricati, 32)])),
            "getInstalledStickerSets" => Ok(o("stickerSets").with("sets", vec![o("stickerSetInfo").with("id", "7000000000000000900").with("title", "Forme").with("size", 48i64)])),
            "getStickerSet" => if r.get("set_id").and_then(Value::as_str) == Some("7000000000000000900") { Ok(o("stickerSet").with("title", "Forme").with("stickers", (30..78).map(|i| sticker(&self.scaricati, i)).collect::<Vec<_>>())) } else { Err((400, "STICKERSET_INVALID")) },
            "getStorageStatisticsFast" => Ok(o("storageStatisticsFast").with("files_size", self.scaricati.len() as i64 * 1_500_000).with("file_count", self.scaricati.len()).with("database_size", 2_000_000i64)),
            "optimizeStorage" => {
                // come TDLib: un nome che non conosce fa rifiutare tutta la richiesta
                const TIPI: [&str; 18] = ["Animation", "Audio", "Document", "LivePhotoVideo", "Photo", "PhotoStory", "SelfDestructingLivePhotoVideo", "SelfDestructingPhoto", "SelfDestructingVideo", "SelfDestructingVideoNote", "SelfDestructingVoiceNote", "Sticker", "Thumbnail", "Unknown", "Video", "VideoNote", "VideoStory", "VoiceNote"];
                if r.get("file_types").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_object).any(|t| !t.get("@type").and_then(Value::as_str).and_then(|t| t.strip_prefix("fileType")).is_some_and(|t| TIPI.contains(&t))) {
                    return Err((400, "Failed to parse JSON object as TDLib request: Unknown class"))
                }
                // chi e' escluso tiene i suoi; dei documenti (12, 13) si occupa solo chi li nomina
                let tutti = r.get("file_types").and_then(Value::as_list).is_some_and(|v| v.iter().filter_map(Value::as_object).any(|t| t.get("@type").and_then(Value::as_str) == Some("fileTypeDocument")));
                let salva = r.get("exclude_chat_ids").and_then(Value::as_list).and_then(|v| v.first()?.as_integer()).unwrap_or(0);
                let via: Vec<i64> = self.scaricati.iter().copied().filter(|f| (tutti || ![12, 13].contains(f)) && salva != if *f == 15 { 7 } else { FORUM }).collect();
                self.scaricati.retain(|f| !via.contains(f));
                for f in via { let f = file(&self.scaricati, f, "MAI", 90_000); self.di(o("updateFile").with("file", f)) }
                Ok(o("storageStatistics"))
            }
            "cancelDownloadFile" => { self.scaricati.retain(|f| *f != n(r, "file_id")); let f = file(&self.scaricati, n(r, "file_id"), "MAI", 90_000); self.di(o("updateFile").with("file", f)); ok() }
            // la ricerca: contatti (5 e 7 hanno gia' una chat), e gente e canali che si trovano solo cercando
            "searchContacts" => {
                let q = r.get("query").and_then(Value::as_str).unwrap_or("").to_lowercase();
                Ok(o("users").with("user_ids", RUBRICA.iter().filter(|p| format!("{} {} {}", p.1, p.2, p.3).to_lowercase().split(' ').any(|x| x.starts_with(&q))).map(|p| p.0).collect::<Vec<_>>()))
            }
            "searchPublicChats" => {
                let q = r.get("query").and_then(Value::as_str).unwrap_or("").to_lowercase();
                if q.chars().count() < 4 { return Ok(o("chats").with("chat_ids", Vec::<Value>::new())) }
                let v: Vec<i64> = [(21i64, "vera lontana veralontana"), (CANALE, "veramente notizie veranotizie"), (CHIUSO, "pescatori pescatoriveri"), (24, "vera eliminata")].into_iter().filter(|x| x.1.split(' ').any(|p| p.starts_with(&q))).map(|x| x.0).collect();
                for id in &v { if *id != 24 { self.fuori(*id); } }
                Ok(o("chats").with("chat_ids", v))
            }
            "getUser" => RUBRICA.iter().chain(&[(21, "Vera", "Lontana", "veralontana"), (23, "Nora", "Numero", ""), (24, "", "", "")]).find(|p| p.0 == n(r, "user_id")).map(|p| o("user").with("id", p.0).with("first_name", p.1).with("last_name", p.2).with("phone_number", if p.3.is_empty() { format!("3900000000{}", p.0) } else { String::new() }).with("type", o(if p.0 == 24 { "userTypeDeleted" } else { "userTypeRegular" }))
                .with("usernames", if p.3.is_empty() { Value::Null } else { o("usernames").with("active_usernames", vec![p.3]).into() })).ok_or((404, "Not Found")),
            "searchUserByPhoneNumber" => if r.get("phone_number").and_then(Value::as_str) == Some("+390000000023") { Ok(o("user").with("id", 23i64)) } else { Err((404, "Not Found")) },
            "searchPublicChat" => match r.get("username").and_then(Value::as_str) { Some("saraesempio") => Ok(o("chat").with("id", 5i64)), Some("veralontana") => { self.fuori(21); Ok(o("chat").with("id", 21i64)) } _ => Err((400, "USERNAME_NOT_OCCUPIED")) },
            "getSupergroup" => Ok(o("supergroup").with("id", 44i64).with("usernames", o("usernames").with("active_usernames", vec!["veranotizie"]))),
            "createPrivateChat" => { let id = n(r, "user_id"); Ok(if id > 8 { self.fuori(id) } else { o("chat").with("id", id) }) }
            "getChat" if [CANALE, CHIUSO].contains(&chat) => Ok(self.fuori(chat)),
            "joinChat" if chat == CANALE => {
                self.di(o("updateSupergroup").with("supergroup", o("supergroup").with("id", 44i64).with("member_count", 901i64).with("status", o("chatMemberStatusMember"))));
                self.ultimo(chat); Ok(o("chatJoinResultSuccess").with("chat_id", chat))
            }
            "joinChat" if chat == CHIUSO => Ok(o("chatJoinResultRequestSent")),
            "searchChatMessages" if dentro(r, &["filter", "@type"]).is_some() => {
                let a = dentro(r, &["topic_id", "forum_topic_id"]).and_then(Value::as_integer).unwrap_or(0);
                elenco(self.messaggi.iter().rev().filter(|m| m.chat == chat && m.fissato && (a == 0 || m.argomento == a)).map(|m| self.forma(m)).collect())
            }
            "searchChatMessages" | "searchMessages" => {
                let q = r.get("query").and_then(Value::as_str).unwrap_or("").to_lowercase();
                elenco(self.messaggi.iter().rev().filter(|m| (tipo == "searchMessages" || m.chat == chat) && m.testo.to_lowercase().contains(&q)).map(|m| self.forma(m)).collect())
            }
            "getMessage" => trovato.map(|i| self.forma(&self.messaggi[i])).ok_or((404, "Not Found")),
            "getMessageProperties" => Ok(o("messageProperties").with("can_be_forwarded", true).with("can_be_pinned", chat != GRUPPO).with("can_be_deleted_for_all_users", trovato.is_some_and(|i| self.messaggi[i].da == IO)).with("can_be_deleted_only_for_self", true)),
            "setPollAnswer" => {
                let i = trovato.filter(|i| self.messaggi[*i].testo.starts_with("sondaggio|")).ok_or((400, "Message not found"))?;
                if self.messaggi[i].testo.contains("Da anonimo?") { return Err((400, "ANONYMOUS_REACTIONS_DISABLED")) }
                let v: Vec<i64> = r.get("option_ids").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_integer).collect();
                self.voti.retain(|x| x.0 != mid);
                if !v.is_empty() { self.voti.push((mid, v)) }
                let c = self.contenuto(&self.messaggi[i]);
                self.di(o("updatePoll").with("poll", c.get("poll").cloned().unwrap_or(Value::Null))); ok()
            }
            "getChat" => Ok(o("chat").with("id", chat).with("notification_settings", o("chatNotificationSettings").with("use_default_mute_for", true).with("sound_id", "77"))),
            "sendMessage" => {
                let t = dentro(r, &["input_message_content", "text", "text"]).or(dentro(r, &["input_message_content", "caption", "text"])).and_then(Value::as_str).unwrap_or("").to_string();
                let t = match dentro(r, &["input_message_content", "voice_note", "voice_note", "path"]).and_then(Value::as_str) { Some(p) => format!("vocale|{}|{p}", dentro(r, &["input_message_content", "voice_note", "duration"]).and_then(Value::as_integer).unwrap_or(0)), None => t };
                let t = match dentro(r, &["input_message_content", "sticker", "sticker", "id"]).and_then(Value::as_integer) { Some(i) => format!("sticker|{i}"), None => t };
                let t = match dentro(r, &["input_message_content", "question", "text"]).and_then(Value::as_str) {
                    Some(d) => {
                        let ha = |k: &str| matches!(dentro(r, &["input_message_content", k]), Some(Value::Bool(true)));
                        let scelte: Vec<&str> = dentro(r, &["input_message_content", "options"]).and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(|x| dentro(x.as_object()?, &["text", "text"])?.as_str()).collect();
                        format!("sondaggio|{}{}|{d}|{}", if ha("allows_multiple_answers") { "piu" } else { "" }, if ha("is_anonymous") { "" } else { "palese" }, scelte.join(";"))
                    }
                    None => t,
                };
                let argomento = dentro(r, &["topic_id", "forum_topic_id"]).and_then(Value::as_integer).unwrap_or(if chat == FORUM { 1 } else { 0 });
                let id = self.nuovo(chat, argomento, IO, &t, adesso(), dentro(r, &["reply_to", "message_id"]).and_then(Value::as_integer).unwrap_or(0));
                let m = self.forma(self.messaggi.last().unwrap());
                self.di(o("updateNewMessage").with("message", m.clone()));
                self.ultimo(chat);
                self.di(o("updateChatDraftMessage").with("chat_id", chat).with("draft_message", Value::Null).with("positions", Vec::<Value>::new()));
                if t.starts_with("vocale|") { self.di(o("updateMessageSendSucceeded").with("message", m.clone()).with("old_message_id", 1i64)) }
                if t == "rispondimi" {
                    let chi = if chat < 0 { 6 } else { chat };
                    self.nuovo(chat, argomento, chi, "Eccomi", adesso(), id);
                    let m = self.forma(self.messaggi.last().unwrap());
                    self.di(o("updateNewMessage").with("message", m));
                    self.di(o("updateChatReadInbox").with("chat_id", chat).with("last_read_inbox_message_id", id).with("unread_count", 1i64));
                    self.ultimo(chat);
                }
                Ok(m)
            }
            "editMessageText" => { let i = trovato.ok_or((400, "Message not found"))?; self.messaggi[i].testo = dentro(r, &["input_message_content", "text", "text"]).and_then(Value::as_str).unwrap_or("").into(); self.ultimo(chat); Ok(self.forma(&self.messaggi[i])) }
            "addMessageReaction" | "removeMessageReaction" => {
                let i = trovato.ok_or((400, "Message not found"))?;
                self.messaggi[i].reazione = if tipo.starts_with("add") { dentro(r, &["reaction_type", "emoji"]).and_then(Value::as_str).map(str::to_string) } else { None };
                self.di(o("updateMessageInteractionInfo").with("chat_id", chat).with("message_id", mid)); ok()
            }
            "deleteMessages" => { let ids: Vec<i64> = r.get("message_ids").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_integer).collect(); self.messaggi.retain(|m| !(m.chat == chat && ids.contains(&m.id))); self.di(o("updateDeleteMessages").with("chat_id", chat)); self.ultimo(chat); ok() }
            "setChatDraftMessage" if r.get("topic_id").is_some() => { let a = dentro(r, &["topic_id", "forum_topic_id"]).cloned().unwrap_or(Value::Null); self.di(o("updateForumTopic").with("chat_id", chat).with("forum_topic_id", a).with("draft_message", r.get("draft_message").cloned().unwrap_or(Value::Null))); ok() }
            "setChatDraftMessage" => { self.di(o("updateChatDraftMessage").with("chat_id", chat).with("draft_message", r.get("draft_message").cloned().unwrap_or(Value::Null)).with("positions", Vec::<Value>::new())); ok() }
            "toggleChatIsPinned" => { self.ordine += 1; let si = matches!(r.get("is_pinned"), Some(Value::Bool(true))); let p = self.posizione(chat, self.ordine + if si { 1 << 40 } else { 0 }, si); self.di(o("updateChatPosition").with("chat_id", chat).with("position", p)); ok() }
            "setChatNotificationSettings" => { self.di(o("updateChatNotificationSettings").with("chat_id", chat).with("notification_settings", r.get("notification_settings").cloned().unwrap_or(Value::Null))); ok() }
            "viewMessages" => { let u = r.get("message_ids").and_then(Value::as_list).unwrap_or(&[]).iter().filter_map(Value::as_integer).max().unwrap_or(0); if let Some(a) = self.messaggi.iter().find(|m| m.id == u).map(|m| m.argomento).filter(|a| *a != 0) { self.letti.push((a, u)); self.di(o("updateForumTopic").with("chat_id", chat).with("forum_topic_id", a).with("last_read_inbox_message_id", u)); return ok() } /* il conto del gruppo resta com'era, come fa Telegram */ self.di(o("updateChatReadInbox").with("chat_id", chat).with("last_read_inbox_message_id", u).with("unread_count", 0i64)); ok() }
            "toggleChatIsMarkedAsUnread" => { self.di(o("updateChatIsMarkedAsUnread").with("chat_id", chat).with("is_marked_as_unread", r.get("is_marked_as_unread").cloned().unwrap_or(Value::Null))); ok() }
            "forwardMessages" => {
                let id = r.get("message_ids").and_then(Value::as_list).and_then(|v| v.first()?.as_integer()).unwrap_or(0);
                let t = self.messaggi.iter().find(|m| m.chat == n(r, "from_chat_id") && m.id == id).map(|m| m.testo.clone()).ok_or((400, "Message not found"))?;
                self.nuovo(chat, 0, IO, &t, adesso(), 0);
                let m = self.forma(self.messaggi.last().unwrap());
                self.di(o("updateNewMessage").with("message", m.clone())); self.ultimo(chat); elenco(vec![m])
            }
            "pinChatMessage" | "unpinChatMessage" => {
                let i = trovato.ok_or((400, "Message not found"))?;
                self.messaggi[i].fissato = tipo == "pinChatMessage";
                self.di(o("updateMessageIsPinned").with("chat_id", chat).with("message_id", mid).with("is_pinned", self.messaggi[i].fissato));
                if tipo == "pinChatMessage" {
                    let argomento = self.messaggi[i].argomento;
                    self.nuovo(chat, argomento, IO, "\u{1}fissa", adesso(), 0);
                    let m = self.forma(self.messaggi.last().unwrap());
                    self.di(o("updateNewMessage").with("message", m)); self.ultimo(chat);
                }
                ok()
            }
            "leaveChat" if chat < 0 => { self.di(o("updateSupergroup").with("supergroup", o("supergroup").with("id", -1000000000000 - chat).with("member_count", 3i64).with("status", o("chatMemberStatusLeft")))); self.sparisci(chat); ok() }
            "deleteChatHistory" if chat > 0 => { self.messaggi.retain(|m| m.chat != chat); self.sparisci(chat); ok() }
            "openChat" | "closeChat" => ok(),
            _ => Err((400, "richiesta che il Telegram finto non conosce")),
        }
    }
}

#[no_mangle]
pub extern "C" fn td_create_client_id() -> c_int { 1 }

/// # Safety
/// `testo` e' una stringa C valida, come per TDLib.
#[no_mangle]
pub unsafe extern "C" fn td_send(_cliente: c_int, richiesta: *const c_char) {
    let t = unsafe { CStr::from_ptr(richiesta) }.to_string_lossy().into_owned();
    let Ok(Value::Object(r)) = json::parse(&t) else { return };
    let mut m = MONDO.lock().unwrap();
    if let Some(f) = std::env::var_os("THECHAT_FINTA_LOG") { if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(f) { let _ = writeln!(f, "{t}"); } }
    if !m.svegliato { m.svegliato = true; m.stato("authorizationStateWaitTdlibParameters") }
    let mut a = match m.rispondi(&r) { Ok(x) => x, Err((c, x)) => o("error").with("code", c).with("message", x) };
    if let Some(e) = r.get("@extra") { a.set("@extra", e.clone()); m.di(a) }
}

#[no_mangle]
pub extern "C" fn td_receive(attesa: c_double) -> *const c_char {
    static ULTIMO: Mutex<Option<CString>> = Mutex::new(None);
    let mut m = MONDO.lock().unwrap();
    if m.coda.is_empty() { m = SVEGLIA.wait_timeout(m, Duration::from_secs_f64(attesa.min(1.0))).unwrap().0 }
    let Some(t) = m.coda.pop_front() else { return std::ptr::null() };
    let mut u = ULTIMO.lock().unwrap();
    *u = CString::new(t).ok();
    u.as_ref().map_or(std::ptr::null(), |x| x.as_ptr())
}

/// # Safety
/// Come `td_send`.
#[no_mangle]
pub unsafe extern "C" fn td_execute(_richiesta: *const c_char) -> *const c_char { std::ptr::null() }
