// LA LOGICA DELLA FINESTRA, quella di `src/main.rs`: disegna cio' che le dice il motore e gli manda gli stessi comandi del
// terminale. Con Telegram e WhatsApp non parla mai lei. Tutto sta nel filo dell'interfaccia, tranne i due fili in fondo.
import AppKit

/// Quanti messaggi si chiedono aprendo una chat, e ogni volta che si sale.
private let PAGINA = 40
let WHATSAPP = 0, TELEGRAM = 1
let NOMI = ["WhatsApp", "Telegram"]
/// Cio' che un clic mostra in grande.
private let IN_GRANDE: Set<String> = ["foto", "video", "videomessaggio"]

func servizioDi(_ id: Int64) -> Int { id >= 1 << 52 ? WHATSAPP : TELEGRAM }
/// `chat`, o `chat:argomento`.
func nomeId(_ chat: Int64, _ argomento: Int64) -> String { argomento == 0 ? "\(chat)" : "\(chat):\(argomento)" }
func leggiId(_ id: String) -> (Int64, Int64) {
    let p = id.split(separator: ":", maxSplits: 1)
    return (p.first.flatMap { Int64($0) } ?? 0, p.count > 1 ? Int64(p[1]) ?? 0 : 0)
}
/// L'id con cui i comandi nominano una chat: lo stesso conto di `id_chat` in `src/comandi.rs`.
func idChat(_ chat: Int64) -> String {
    let fnv = { (seme: UInt64) in "telegram:\(chat)".utf8.reduce(seme) { ($0 ^ UInt64($1)) &* 0x0000_0100_0000_01b3 } }
    let mescola = { (h: UInt64) -> UInt64 in let h = (h ^ (h >> 33)) &* 0xff51_afd7_ed55_8ccd; return h ^ (h >> 33) }
    return String(format: "%016llx%016llx", mescola(fnv(0xcbf2_9ce4_8422_2325)), mescola(fnv(0x9e37_79b9_7f4a_7c15)))
}
func quantoPesa(_ byte: Int64) -> String {
    let n: Double, u: String
    switch byte {
    case ..<1024: return "\(byte) B"
    case ..<1_048_576: (n, u) = (Double(byte) / 1024, "KB")
    case ..<1_073_741_824: (n, u) = (Double(byte) / 1_048_576, "MB")
    default: (n, u) = (Double(byte) / 1_073_741_824, "GB")
    }
    return n < 10 ? String(format: "%.1f", n).replacingOccurrences(of: ".", with: ",") + " " + u : String(format: "%.0f", n) + " " + u
}
func iniziali(_ nome: String) -> String {
    nome.split(whereSeparator: \.isWhitespace).compactMap { $0.first { $0.isLetter || $0.isNumber } }.prefix(2).map { $0.uppercased() }.joined()
}
func minuti(_ s: Double) -> String { let s = Int(max(0, s)); return String(format: "%d:%02d", s / 60, s % 60) }
private func aCapoVia(_ t: String) -> String { t.replacingOccurrences(of: "\n", with: " ") }

/// Cio' che si sta facendo sopra la casella.
enum Sopra: Equatable { case niente, rispondi(Int64), modifica(Int64), file(URL) }
/// Cosa elenca la barra: le chat, le archiviate, o gli argomenti di un gruppo.
enum Luogo: Equatable { case chat, archivio, gruppo(Int64) }
/// Cosa fare di un file, appena e' arrivato.
enum Fine { case suona, allarga, apri, cartella, salva }

/// Cio' che il filo che ascolta il motore deve chiedere.
struct Giro { var chat: Int64 = 0, argomento: Int64 = 0, gruppo: Int64 = 0, quanti = 0, attiva = false, subito = false }
/// Cio' che fa muovere quel filo: la persona, o il motore.
enum Sveglia { case giro(Giro), cambiato(apri: Int64, argomento: Int64, nuovo: Bool) }

/// Una coda fra due fili: chi legge dorme finche' non c'e' qualcosa.
final class Coda<T> {
    private let c = NSCondition()
    private var v: [T] = []
    func manda(_ x: T) { c.lock(); v.append(x); c.signal(); c.unlock() }
    /// Tutto cio' che c'e'; vuoto se il tempo e' finito.
    func prendi(entro: TimeInterval?) -> [T] {
        c.lock(); defer { c.unlock() }
        let fine = entro.map { Date().addingTimeInterval($0) }
        while v.isEmpty { if let fine { if !c.wait(until: fine) { break } } else { c.wait() } }
        defer { v.removeAll() }
        return v
    }
}

final class Finestra {
    static let io = Finestra()
    private let s = Stato.qui
    private let sveglie = Coda<Sveglia>()
    private(set) var giro = Giro()
    /// L'ultima vista arrivata dal motore.
    private(set) var vista: O = [:]
    /// La bozza che il motore conosce per la chat aperta: se nella casella c'e' altro, l'ha scritto la persona.
    private var bozzaNota = ""
    private var sopra = Sopra.niente
    private var foto: [String: NSImage?] = [:]
    private var codice = ""
    private var letti: Int64 = 0
    private var avvisi = 0
    private var luogo = Luogo.chat
    /// Da dove si e' entrati in un gruppo: li' riporta la freccia.
    private var prima = Luogo.chat
    /// I file che la persona ha chiesto e non sono ancora arrivati.
    private var attesi: [(id: Int64, fine: Fine)] = []
    /// La foto grande, o il video, sopra la chat (0: nessuno).
    private var visore: Int64 = 0
    let filmato = Filmato()
    private var daRidisegnare = false

    func parti() {
        Thread.detachNewThread { [self] in aspetta() }
        Thread.detachNewThread { [self] in ascolta() }
    }

    /// Scrive solo cio' che e' cambiato: il resto non si ridisegna.
    private func metti<T: Equatable>(_ k: ReferenceWritableKeyPath<Stato, T>, _ v: T) { if s[keyPath: k] != v { s[keyPath: k] = v } }

    private func sveglia() {
        giro.attiva = guarda()
        var g = giro
        g.subito = true
        sveglie.manda(.giro(g))
    }

    /// La persona sta guardando la chat: la finestra e' davanti e si vede, e mostra le chat.
    func guarda() -> Bool { delegato.davanti && s.vista == "chat" }

    /// La persona e' arrivata davanti alla chat, o se n'e' andata: si rilegge solo se e' arrivata.
    func sguardo() {
        let attiva = guarda()
        filmato.davanti(delegato.davanti)
        if attiva == giro.attiva { return }
        giro.attiva = attiva
        sveglie.manda(.giro(giro))
        if attiva { disegna() }
    }

    func dice(_ errore: String) {
        avvisi += 1
        let questo = avvisi
        s.avviso = errore
        DispatchQueue.main.asyncAfter(deadline: .now() + 6) { [self] in if avvisi == questo { s.avviso = "" } }
    }

    /// Tante immagini pronte insieme si disegnano una volta sola.
    private func ridisegna() {
        if daRidisegnare { return }
        daRidisegnare = true
        DispatchQueue.main.async { [self] in daRidisegnare = false; disegna() }
    }

    /// La foto se e' pronta; altrimenti la prepara un altro filo, rimpicciolita, e poi si ridisegna.
    private func foto(_ percorso: String, _ lato: Int) -> NSImage? {
        if percorso.isEmpty { return nil }
        let chiave = "\(lato):\(percorso)"
        if let f = foto[chiave] { return f }
        foto[chiave] = .some(nil)
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            guard let i = Sistema.rimpicciolita(URL(fileURLWithPath: percorso), lato) else { return }
            DispatchQueue.main.async { [self] in foto[chiave] = i; ridisegna() }
        }
        return nil
    }

    private func mini(_ id: Int64, _ dati: String) -> NSImage? {
        if dati.isEmpty { return nil }
        let chiave = "mini:\(id)"
        if let f = foto[chiave] { return f }
        let i = Sistema.mini(dati)
        foto[chiave] = .some(i)
        return i
    }

    /// Porta nella finestra l'ultima vista. Cio' che non e' cambiato non si tocca.
    func disegna() {
        let v = vista
        // l'accesso del servizio scelto
        let quale = s.servizio == 0 ? WHATSAPP : TELEGRAM
        let servizi = v.lista("servizi")
        let questo: O = servizi.indices.contains(quale) ? servizi[quale] : [:]
        let entrato = { (q: Int) in servizi.indices.contains(q) && servizi[q].b("pronto") }
        metti(\.whatsappDentro, entrato(WHATSAPP))
        metti(\.telegramDentro, entrato(TELEGRAM))
        let pronto = entrato(quale)
        let suggerimento = questo.t("suggerimento"), codice = questo.t("codice")
        if codice != self.codice { self.codice = codice; s.qr = Sistema.qr(codice) }
        let (passo, detto): (String, String) = switch questo.t("accesso") {
        case "serve il codice QR" where codice.isEmpty: ("qr", suggerimento.isEmpty
            ? "THE CHAT diventa un dispositivo collegato al tuo WhatsApp, come WhatsApp Web. WhatsApp vieta le app non ufficiali, e può bloccare il numero."
            : suggerimento.prefix(1).uppercased() + suggerimento.dropFirst() + ".")
        case "serve il codice QR": ("qr", "Sul telefono: WhatsApp › Impostazioni › Dispositivi collegati › Collega un dispositivo, poi inquadra questo codice.")
        case "collegato": ("", "")
        case "mancano api_id e api_hash": ("api", "Sul sito di Telegram crea un'applicazione (nome a piacere, tipo Desktop) e copia qui api_id e api_hash. Restano su questo Mac, cifrati.")
        case "serve il numero": ("telefono", "Il tuo numero, col prefisso del Paese.")
        case "serve il codice": ("codice", "Il codice è arrivato nell'app Telegram del telefono, oppure per SMS.")
        case "serve la password": ("password", "La password della verifica in due passaggi." + (suggerimento.isEmpty ? "" : " Suggerimento: \(suggerimento)"))
        case "", "spento", "in uscita": ("attesa", "Un momento…")
        case let altro: ("attesa", altro)
        }
        if s.passo != passo { metti(\.passoErrore, "") }
        metti(\.passo, passo)
        metti(\.passoDetto, detto)
        metti(\.senzaRete, pronto && !questo.b("rete"))
        if let i = v.o("settings") { metti(\.leve, i.compactMapValues { ($0 as? NSNumber)?.boolValue }) }
        // l'elenco
        let cerca = s.cercato.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let trovata = { (c: O) in cerca.isEmpty || c.t("nome").lowercased().contains(cerca) || c.t("ultimo").lowercased().contains(cerca) }
        let deiDue = v.lista("chat")
        let daLeggere = { (q: Int) in deiDue.filter { servizioDi($0.n("chat")) == q && !$0.b("silenziata") }.reduce(0) { $0 + Int($1.n("non_letti")) } }
        metti(\.nonLettiTelegram, daLeggere(TELEGRAM))
        metti(\.nonLettiWhatsApp, daLeggere(WHATSAPP))
        let tutte = deiDue.filter { servizioDi($0.n("chat")) == quale }
        let archivio = tutte.filter { $0.b("archiviata") }
        if archivio.isEmpty && luogo == .archivio { luogo = .chat }
        metti(\.archiviate, luogo == .chat && cerca.isEmpty ? archivio.count : 0)
        metti(\.archiviateNonLetti, archivio.reduce(0) { $0 + Int($1.n("non_letti")) })
        let argomenti = v.o("argomenti").flatMap { a in luogo == .gruppo(a.n("gruppo")) ? a : nil }
        let voci: [VoceChat]
        if case .gruppo(let g) = luogo {
            metti(\.luogo, tutte.first { $0.n("chat") == g }?.t("nome") ?? "Gruppo")
            metti(\.elencoVuoto, argomenti.map { !$0.t("errore").isEmpty ? "Telegram: " + $0.t("errore") : $0["lista"] is [O] ? "Nessun argomento" : "Un momento…" } ?? "Un momento…")
            voci = (argomenti?.lista("lista") ?? []).filter(trovata).map { a in
                let bozza = !a.t("bozza").isEmpty && (g, a.n("id")) != (giro.chat, giro.argomento)
                return VoceChat(id: nomeId(g, a.n("id")), nome: a.t("nome"), iniziali: iniziali(a.t("nome")), ultimo: bozza ? aCapoVia(a.t("bozza")) : a.t("ultimo"), bozza: bozza, ora: a.t("ora"),
                                nonLetti: Int(a.n("non_letti")), fissata: a.b("fissato"), silenziata: a.b("silenziato"), argomento: true)
            }
        } else {
            let inArchivio = luogo == .archivio
            metti(\.luogo, inArchivio ? "Archiviate" : "")
            metti(\.elencoVuoto, "Nessuna chat")
            // cercando si guarda dappertutto; altrimenti ogni elenco mostra le sue
            voci = tutte.filter { (!cerca.isEmpty || $0.b("archiviata") == inArchivio) && trovata($0) }.map { c in
                let bozza = !c.t("bozza").isEmpty && (c.n("chat"), 0) != (giro.chat, giro.argomento)
                return VoceChat(id: "\(c.n("chat"))", nome: c.t("nome"), iniziali: iniziali(c.t("nome")), ultimo: bozza ? aCapoVia(c.t("bozza")) : c.t("ultimo"), bozza: bozza, ora: c.t("ora"),
                                nonLetti: Int(c.n("non_letti")), fissata: c.b("fissata"), silenziata: c.b("silenziata"), gruppo: c.b("forum"), siLascia: c.b("si_lascia"),
                                canale: c.t("genere") == "canale", archiviata: c.b("archiviata"), foto: foto(c.t("foto"), 72))
            }
        }
        metti(\.chat, voci)
        // la chat aperta
        if let a = v.o("aperta"), giro.chat != 0, (a.n("chat"), a.n("argomento")) == (giro.chat, giro.argomento) {
            let questa = nomeId(giro.chat, giro.argomento)
            let nuova = s.aperta != questa
            metti(\.apertaNome, a.t("nome"))
            metti(\.apertaIniziali, iniziali(a.t("nome")))
            metti(\.apertaSotto, a.t("sotto"))
            metti(\.apertaFoto, foto(a.t("foto"), 72))
            let m = messaggiDi(a)
            metti(\.altriVecchi, m.count >= giro.quanti)
            metti(\.messaggi, m)
            metti(\.aperta, questa)
            metti(\.apertaGruppo, giro.argomento != 0 ? "\(giro.chat)" : "")
            // la bozza scritta altrove (dall'AI, dal telefono) entra nella casella se la persona non ci ha scritto altro
            let bozza = a.t("bozza")
            if nuova || (bozza != bozzaNota && s.bozza == bozzaNota && sopra == .niente) { metti(\.bozza, bozza) }
            bozzaNota = bozza
            if let e = a["errore"] as? String { dice(e.hasPrefix(NOMI[quale]) ? e : "\(NOMI[quale]): \(e)") }
            segnaLetti(a)
        } else if giro.chat == 0 || (pronto && !v.isEmpty && !tutte.contains { $0.n("chat") == giro.chat }) || passo != "" {
            (giro.chat, giro.argomento) = (0, 0)
            metti(\.aperta, "")
            metti(\.apertaGruppo, "")
        }
        arrivati()
        if visore != 0, let f = fileDi(visore) { metti(\.visoreAttesa, f.percento.map { "\($0)%" } ?? "Un momento…") }
    }

    private func messaggiDi(_ a: O) -> [Messaggio] {
        let tutti = a.lista("messaggi"), scarica = s.leva("scarica_foto")
        var breve: [Int64: String] = [:]
        for m in tutti { breve[m.n("id")] = (m.b("mio") ? "Tu" : m.t("autore")) + ": " + (m.t("testo").isEmpty ? "[\(m.t("tipo"))]" : aCapoVia(m.t("testo"))) }
        var giorno = ""
        return tutti.map { m in
            var x = Messaggio()
            let (testo, tipo, file, peso) = (m.t("testo"), m.t("tipo"), m.t("file"), quantoPesa(m.n("byte")))
            if m.t("giorno") != giorno { giorno = m.t("giorno"); x.giorno = giorno }
            let foto_ = tipo == "foto", percento = m.intero("percento"), qui = !m.t("percorso").isEmpty
            x.id = "\(m.n("id"))"
            x.mio = m.b("mio")
            x.autore = m.t("nome")
            let r = m.n("risponde_a")
            x.risposta = r == 0 ? "" : breve[r] ?? "un messaggio di prima"
            x.testo = testo.isEmpty && file.isEmpty ? "[\(tipo)]" : testo
            x.diTesto = tipo == "testo"
            x.file = file.isEmpty ? "" : tipo == "vocale" ? "Messaggio vocale" : tipo == "videomessaggio" ? "Videomessaggio" : file
            // foto, video e gif hanno il loro riquadro, gia' della misura giusta prima che l'immagine arrivi
            x.siVede = foto_ || (["video", "gif"].contains(tipo) && !file.isEmpty)
            x.foto = foto(m.t(foto_ ? "percorso" : "miniatura"), 640) ?? (x.siVede ? mini(m.n("id"), m.t("mini")) : nil)
            if m.n("largo") > 0 && m.n("alto") > 0 { x.rapporto = CGFloat(m.n("alto")) / CGFloat(m.n("largo")) }
            x.segno = if let percento { "\(percento)%" } else if tipo == "gif" { "GIF" } else if tipo == "video" { qui ? "▶" : "▶  \(peso)" } else if foto_ && !qui && !scarica { peso } else { "" }
            let e = (file as NSString).pathExtension.uppercased()
            x.estensione = e.isEmpty || e.utf8.count > 5 ? "FILE" : e
            x.sottoFile = if let percento { x.mio && !qui ? "\(peso) · \(percento)%" : "\(percento)% di \(peso) · premi per fermare" } else { "\(peso) · \(qui ? "premi per aprire" : "premi per scaricare")" }
            x.fissato = m.b("fissato")
            x.ora = (x.fissato ? "fissato · " : "") + (m.t("stato") == "fallito" ? "non inviato " : m.b("modificato") ? "modificato " : "") + m.t("solo_ora")
            x.stato = ["in invio": 1, "inviato": 2, "letto": 3, "fallito": 4][m.t("stato")] ?? 0
            let reazioni = m.parole("reazioni")
            x.reazioni = reazioni.map { $0.replacingOccurrences(of: " (anche tu)", with: "").replacingOccurrences(of: "\u{2764} ", with: "\u{2764}\u{fe0f} ", options: .literal) }.joined(separator: "   ")
            x.miaReazione = reazioni.contains { $0.hasSuffix("(anche tu)") }
            // su Telegram, in una chat a due, si toglie per tutti anche cio' che ha scritto l'altro
            x.perTutti = x.mio || (servizioDi(giro.chat) == TELEGRAM && giro.chat > 0)
            x.inoltrabile = !["sondaggio", "chiamata", "scaduto", "solo dal telefono", "altro"].contains(tipo) && !["in invio", "fallito"].contains(m.t("stato"))
            return x
        }
    }

    /// Letta e' la chat che la persona ha davanti: finestra in primo piano, e la vista sulla chat.
    private func segnaLetti(_ a: O) {
        let altrui = a.lista("messaggi").filter { !$0.b("mio") }.map { $0.n("id") }
        guard let ultimo = altrui.max(), a.n("non_letti") != 0, ultimo != letti, guarda() else { return }
        letti = ultimo
        Avvisi.qui.togli(giro.chat, giro.argomento)
        let corpo: O = ["chat": giro.chat, "argomento": giro.argomento, "messaggi": altrui]
        DispatchQueue.global().async { _ = try? Canale.chiedi("/letti", corpo) }
    }

    /// Un comando al motore, lo stesso del terminale; se rifiuta lo si legge in basso. `poi` ha i dati, o niente se ha rifiutato.
    private func comando(_ id: String, _ params: O, _ poi: @escaping (O?) -> Void = { _ in }) {
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            let r = try? Canale.chiedi("/commands", ["id": id, "params": params, "finestra": true])
            DispatchQueue.main.async { [self] in
                if let r, r.b("ok") { poi(r.lista("results").first?.o("data") ?? [:]) } else {
                    let detto = r?.t("error") ?? "il motore non risponde"
                    dice(detto.hasPrefix("\(id): ") ? String(detto.dropFirst(id.count + 2)) : detto)
                    poi(nil)
                }
                sveglia()
            }
        }
    }

    /// La chat aperta, e il suo argomento, come parametri di un comando.
    private func qui() -> O { let o: O = ["chat": idChat(giro.chat)]; return giro.argomento == 0 ? o : o.con("argomento", giro.argomento) }

    private var daSalvare: Bool { if case .modifica = sopra { return false }; return giro.chat != 0 && s.bozza != bozzaNota }

    /// La casella cambia chat: cio' che la persona ha scritto diventa la bozza di quella che lascia.
    private func salvaBozza() {
        guard daSalvare else { return }
        bozzaNota = s.bozza
        comando("messaggi.bozza", qui().con("testo", s.bozza))
    }

    /// Cambia cio' che elenca la barra.
    private func vai(_ dove: Luogo) {
        giro.gruppo = 0
        if case .gruppo(let g) = dove {
            giro.gruppo = g
            if case .gruppo = luogo {} else { prima = luogo }
        }
        luogo = dove
        s.cercato = ""
        disegna()
        sveglia()
    }

    func scegliServizio(_ q: Int) {
        if q != s.servizio { lascia() }
        s.servizio = q
        s.passoErrore = ""
        mettiVista("chat")
        vai(.chat)
    }
    func mettiVista(_ v: String) { if s.vista != v { s.vista = v; DispatchQueue.main.async { [self] in sguardo() } } }
    func apriArchivio() { vai(.archivio) }
    func indietro() { if case .gruppo = luogo { vai(prima) } else { vai(.chat) } }
    func riduci(_ v: Bool) {
        s.barraRidotta = v
        // la ricerca sparisce con la barra: non deve restare a nascondere le chat
        if v && !s.cercato.isEmpty { s.cercato = ""; disegna() }
    }

    /// Una voce dell'elenco: un gruppo diviso in argomenti si apre nella barra, il resto a destra.
    func scegli(_ id: String) {
        mettiVista("chat")
        let (chat, argomento) = leggiId(id)
        let forum = argomento == 0 && vista.lista("chat").contains { $0.n("chat") == chat && $0.b("forum") }
        if forum { vai(.gruppo(chat)) } else { apri(chat, argomento) }
    }

    /// La chiede il terminale (`chat.apri`), o il clic su un avviso.
    func apriDaFuori(_ chat: Int64, _ argomento: Int64) {
        mettiVista("chat")
        s.servizio = servizioDi(chat)
        luogo = .chat
        apri(chat, argomento)
        if argomento != 0 { vai(.gruppo(chat)) }
    }

    func apri(_ chat: Int64, _ argomento: Int64) {
        if (chat, argomento) == (giro.chat, giro.argomento) || chat == 0 { return }
        cambia()
        (giro.chat, giro.argomento, giro.quanti) = (chat, argomento, PAGINA)
        letti = 0
        if foto.count > 400 { foto.removeAll() }
        sveglia()
    }

    /// Cio' che si lascia, passando a un'altra chat o a nessuna.
    private func cambia() {
        salvaBozza()
        mettiSopra(.niente)
        ferma()
        chiudiVisore()
        attesi.removeAll()
    }

    /// Nessuna chat aperta: si e' passati all'altro servizio.
    func lascia() {
        cambia()
        (giro.chat, giro.argomento) = (0, 0)
        bozzaNota = ""
        metti(\.bozza, "")
        metti(\.aperta, "")
        metti(\.apertaGruppo, "")
    }

    func mettiSopra(_ nuova: Sopra) {
        let breve = { (id: Int64) in aCapoVia(self.s.messaggi.first { $0.id == "\(id)" }?.testo ?? "") }
        metti(\.sopraFoto, nil)
        var detto = ""
        switch nuova {
        case .niente: break
        case .rispondi(let id): detto = "Rispondi a: \(breve(id))"
        case .modifica(let id): detto = "Modifica: \(breve(id))"
        case .file(let f):
            detto = "Allegato: \(f.lastPathComponent) · \(quantoPesa(Int64((try? f.resourceValues(forKeys: [.fileSizeKey]))?.fileSize ?? 0)))"
            // l'anteprima di una foto da mandare
            DispatchQueue.global().async { [self] in
                guard let i = Sistema.rimpicciolita(f, 240) else { return }
                DispatchQueue.main.async { [self] in if sopra == .file(f) { s.sopraFoto = i } }
            }
        }
        metti(\.sopraCasella, detto)
        if case .modifica = sopra { if case .modifica = nuova {} else { metti(\.bozza, bozzaNota) } }
        if nuova != sopra { s.fuoco += 1 }
        sopra = nuova
    }

    func invia() {
        let testo = s.bozza.trimmingCharacters(in: .whitespacesAndNewlines)
        var conFile = false
        if case .file = sopra { conFile = true }
        if giro.chat == 0 || (testo.isEmpty && !conFile) { return }
        var id = "messaggi.invia", p = qui().con("testo", testo)
        switch sopra {
        case .niente: break
        case .rispondi(let a): p["risponde_a"] = a
        case .modifica(let m): id = "messaggi.modifica"; p["messaggio"] = m
        case .file(let f): p["file"] = f.path
        }
        sopra = .niente
        let chat = (giro.chat, giro.argomento)
        metti(\.sopraCasella, "")
        metti(\.sopraFoto, nil)
        metti(\.bozza, "")
        bozzaNota = ""
        s.giu += 1
        comando(id, p) { [self] r in
            // rifiutato: il testo torna nella casella, se nel frattempo non ce n'e' un altro
            if r == nil && (giro.chat, giro.argomento) == chat && s.bozza.isEmpty { s.bozza = testo }
        }
    }

    func allega() { Sistema.scegliFile { [self] f in mettiSopra(.file(f)) } }
    func piuVecchi() { giro.quanti += PAGINA; sveglia() }

    /// Le chat a cui si puo' inoltrare: quelle dello stesso servizio, anche archiviate.
    func inoltraCerca(_ testo: String) {
        let cerca = testo.trimmingCharacters(in: .whitespacesAndNewlines).lowercased(), quale = servizioDi(giro.chat)
        s.inoltraChat = vista.lista("chat").filter { servizioDi($0.n("chat")) == quale && (cerca.isEmpty || $0.t("nome").lowercased().contains(cerca)) }
            .map { VoceChat(id: "\($0.n("chat"))", nome: $0.t("nome"), iniziali: iniziali($0.t("nome")), foto: foto($0.t("foto"), 72)) }
    }
    func inoltraA(_ id: String) {
        let messaggio = Int64(s.inoltra) ?? 0, a = leggiId(id).0
        s.inoltra = ""
        comando("messaggi.inoltra", ["chat": idChat(giro.chat), "messaggio": messaggio, "a": idChat(a)]) { [self] r in if r != nil && giro.chat != a { apri(a, 0) } }
    }

    func suChat(_ id: String, _ cosa: String, _ v: Bool) {
        let (chat, argomento) = leggiId(id)
        var p: O = ["chat": idChat(chat)]
        if argomento != 0 { p["argomento"] = argomento }
        switch cosa {
        case "archivia": comando("chat.archivia", p.con("archiviata", v))
        case "fissa": comando("chat.fissa", p.con("fissata", v))
        case "silenzia": comando("chat.silenzia", p.con("silenziata", v))
        case "esci", "elimina":
            // su WhatsApp, usciti da un gruppo, la chat resta da leggere
            let sparisce = cosa == "elimina" || servizioDi(chat) == TELEGRAM
            comando("chat.\(cosa)", p) { [self] r in if r != nil && sparisce && giro.chat == chat { lascia() } }
        default: comando("chat.segna", p.con("letta", v))
        }
    }

    func suMessaggio(_ id: Int64, _ cosa: String) {
        let p: O = ["chat": idChat(giro.chat), "messaggio": id]
        switch cosa {
        case "rispondi": mettiSopra(.rispondi(id))
        case "modifica":
            let testo = s.messaggi.first { $0.id == "\(id)" }?.testo ?? ""
            salvaBozza()
            mettiSopra(.modifica(id))
            metti(\.bozza, testo)
        case "fissa", "non-fissare": comando("messaggi.fissa", p.con("fissato", cosa == "fissa"))
        case "elimina": comando("messaggi.elimina", p)
        case "elimina-per-tutti": comando("messaggi.elimina", p.con("per_tutti", true))
        // il clic: una foto si allarga, una gif gira, un file arriva e si apre
        case "apri":
            guard let f = fileDi(id) else { return }
            if IN_GRANDE.contains(f.m.t("tipo")) { allarga(id) }
            else if f.percento != nil && !f.m.b("mio") && f.m.t("percorso").isEmpty { smetti(id) }
            else if f.m.t("tipo") == "gif" { if s.gira == "\(id)" { ferma() } else { conIlFile(id, .suona) } }
            else { conIlFile(id, .apri) }
        case "apri-fuori": conIlFile(id, .apri)
        case "cartella": conIlFile(id, .cartella)
        case "salva": conIlFile(id, .salva)
        case "togli-reazione":
            let mia = vista.o("aperta")?.lista("messaggi").first { $0.n("id") == id }?.parole("reazioni").first { $0.hasSuffix("(anche tu)") }
            if let e = mia?.split(separator: " ").first { comando("messaggi.reagisci", p.con("reazione", String(e)).con("togli", true)) }
        default: if cosa.hasPrefix("reagisci ") { comando("messaggi.reagisci", p.con("reazione", String(cosa.dropFirst(9)))) }
        }
    }
    func suVisore(_ cosa: String) { suMessaggio(visore, cosa) }

    // ---- i file

    /// Il messaggio con un file, e a che punto e' se sta scendendo.
    private func fileDi(_ id: Int64) -> (m: O, percento: Int64?)? {
        guard let m = vista.o("aperta")?.lista("messaggi").first(where: { $0.n("id") == id && $0.n("file_id") != 0 }) else { return nil }
        return (m, m.intero("percento"))
    }

    private func scarica(_ file: Int64, smetti: Bool) { DispatchQueue.global().async { _ = try? Canale.chiedi("/scarica", ["file_id": file, "smetti": smetti]) } }

    private func smetti(_ id: Int64) {
        attesi.removeAll { $0.id == id }
        if let f = fileDi(id) { scarica(f.m.n("file_id"), smetti: true) }
        sveglia()
    }

    /// Se il file c'e' lo usa; altrimenti lo chiede, e lo usa quando arriva.
    private func conIlFile(_ id: Int64, _ fine: Fine) {
        guard let m = fileDi(id)?.m else { return }
        let p = URL(fileURLWithPath: m.t("percorso"))
        if m.t("percorso").isEmpty || !Sistema.eFile(p) {
            attesi.removeAll { $0.id == id }
            attesi.append((id, fine))
            scarica(m.n("file_id"), smetti: false)
            return sveglia()
        }
        switch fine {
        case .suona: suona(id, p)
        case .allarga: if visore == id { nelVisore(id, m.t("tipo") != "foto", p) }
        case .apri: Sistema.apri(p)
        case .cartella: Sistema.mostraNellaCartella(p)
        case .salva: Sistema.scegliDove(m.t("file")) { [self] dove in
            DispatchQueue.global(qos: .userInitiated).async { [self] in
                if !Sistema.salva(p, in: dove) { DispatchQueue.main.async { [self] in dice("Il file non si è potuto salvare lì.") } }
            }
        }
        }
    }

    /// I file chiesti che sono arrivati.
    private func arrivati() {
        if attesi.isEmpty { return }
        let pronti = attesi.filter { a in fileDi(a.id).map { !$0.m.t("percorso").isEmpty && Sistema.eFile(URL(fileURLWithPath: $0.m.t("percorso"))) } ?? false }
        attesi.removeAll { a in pronti.contains { $0.id == a.id } }
        for a in pronti { conIlFile(a.id, a.fine) }
    }

    private func ferma() {
        filmato.fermaGif()
        metti(\.gira, "")
        metti(\.giraFile, nil)
    }

    /// Una gif alla volta. Senza la finestra davanti si ferma.
    private func suona(_ id: Int64, _ p: URL) {
        ferma()
        filmato.gif(p, davanti: delegato.davanti) { [self] bene in
            // un formato che macOS non sa leggere: si apre fuori
            if bene { s.giraFile = p; s.gira = "\(id)" } else { ferma(); conIlFile(id, .apri) }
        }
    }

    // ---- la foto grande
    private func allarga(_ id: Int64) {
        guard let m = fileDi(id)?.m else { return }
        ferma()
        fermaVideo()
        attesi.removeAll { $0.fine == .allarga }
        visore = id
        // intanto che arriva si vede la sua immagine piccola
        s.visoreFoto = (m.t("tipo") == "foto" ? nil : foto(m.t("miniatura"), 640)) ?? mini(id, m.t("mini"))
        s.visoreAttesa = "Un momento…"
        s.visoreDetto = "\(m.b("mio") ? "Tu" : m.t("autore")), \(m.t("ora"))"
        s.visorePronto = false
        s.visore = true
        conIlFile(id, .allarga)
    }

    /// Il file c'e': la foto si mostra, il video parte.
    private func nelVisore(_ id: Int64, _ video: Bool, _ p: URL) {
        if video { return suonaVideo(id, p) }
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            let i = Sistema.rimpicciolita(p, 2000)
            DispatchQueue.main.async { [self] in
                if visore != id { return }
                if let i { s.visoreFoto = i; s.visorePronto = true } else { chiudiVisore(); dice("Questa foto non si riesce ad aprire.") }
            }
        }
    }

    private func suonaVideo(_ id: Int64, _ p: URL) {
        fermaVideo()
        s.visoreVideo = true
        filmato.video(p, muto: s.visoreMuto) { [self] e in
            if visore != id { return }
            switch e {
            case .pronto: s.visorePronto = true
            case .punto(let tempo, let durata, let corre):
                metti(\.visoreCorre, corre)
                metti(\.visorePunto, durata > 0 ? tempo / durata : 0)
                metti(\.visoreTempo, "\(minuti(tempo)) / \(minuti(durata))")
            case .illeggibile:
                chiudiVisore()
                dice("macOS non sa leggere questo video qui dentro: lo apro fuori.")
                conIlFile(id, .apri)
            }
        }
    }

    func visorePausa() { filmato.pausa() }
    func visoreSalta(_ dove: Double) { filmato.salta(dove) }
    func visoreSuono() { s.visoreMuto.toggle(); filmato.muto(s.visoreMuto) }

    private func fermaVideo() {
        filmato.fermaVideo()
        metti(\.visoreVideo, false)
        metti(\.visoreCorre, false)
        metti(\.visorePunto, 0)
        metti(\.visoreTempo, "")
    }

    func chiudiVisore() {
        fermaVideo()
        attesi.removeAll { $0.fine == .allarga }
        visore = 0
        metti(\.visore, false)
        metti(\.visoreFoto, nil)
    }

    /// La foto o il video prima (-1) o dopo (1), fra i messaggi caricati.
    func altraFoto(_ passo: Int) {
        let v = (vista.o("aperta")?.lista("messaggi") ?? []).filter { IN_GRANDE.contains($0.t("tipo")) && $0.n("file_id") != 0 }.map { $0.n("id") }
        guard let i = v.firstIndex(of: visore), v.indices.contains(i + passo) else { return }
        allarga(v[i + passo])
    }

    // ---- le impostazioni e l'accesso

    func interruttore(_ nome: String, _ v: Bool) { comando("settings.cambia", [nome: v]) }

    /// Quanto occupano i file.
    func contaSpazio() {
        comando("file.spazio", [:]) { [self] d in
            if let d { metti(\.spazio, "\(d.n("file")) file sul Mac: \(quantoPesa(d.n("byte"))). Più \(quantoPesa(d.n("database"))) di messaggi salvati.") }
        }
    }

    func svuota() {
        chiudiVisore()
        ferma()
        s.spazio = "Elimino…"
        // le immagini gia' disegnate restano finche' si guarda questa chat
        comando("file.svuota", [:]) { [self] _ in contaSpazio() }
    }

    /// Un passo dell'accesso, mandato al motore: non e' un comando, e non lascia eventi.
    func entra(_ passo: String, _ uno: String = "", _ due: String = "") {
        s.passoLavora = true
        s.passoErrore = ""
        let c: O = switch passo {
        case "esci": ["passo": passo, "servizio": uno]
        case "api": ["passo": passo, "api_id": uno, "api_hash": due]
        default: ["passo": passo, "valore": uno]
        }
        DispatchQueue.global(qos: .userInitiated).async { [self] in
            let r = try? Canale.chiedi("/accesso", c)
            DispatchQueue.main.async { [self] in
                s.passoLavora = false
                if r?.b("ok") != true { s.passoErrore = r?.t("error") ?? "il motore non risponde" }
                sveglia()
            }
        }
    }

    // ---- la chiusura

    /// La finestra si nasconde ma l'app resta: detto subito, senza aspettare che macOS dica che non si vede piu'.
    func smettiDiGuardare() {
        giro.attiva = false
        sveglie.manda(.giro(giro))
    }

    /// Fuori dall'interfaccia, quando si chiude tutto: la bozza si salva, nessuna chat e' piu' guardata.
    func ultimeCose() -> () -> Void {
        fermaVideo()
        ferma()
        let bozza: O? = daSalvare ? qui().con("testo", s.bozza) : nil
        return {
            if let bozza { _ = try? Canale.chiedi("/commands", ["id": "messaggi.bozza", "params": bozza, "finestra": true]) }
            _ = try? Canale.chiedi("/revisione", ["attiva": false, "chat": 0])
        }
    }

    // ---- i due fili

    /// Aspetta il motore, e lo avvia se e' spento. Ogni domanda resta aperta finche' non cambia qualcosa.
    private func aspetta() {
        var nota: Int64 = -1, avviato = false, nuovo = true
        while !Motore.chiudo {
            autoreleasepool {   // il filo non finisce mai: senza, ogni risposta resterebbe in memoria
                do {
                    let r = try Canale.chiedi("/attendi", ["revisione": nota])
                    avviato = false   // se si spegne lo si riavvia
                    let r2 = r.n("revisione"), apri = r.n("apri")
                    for a in r.lista("avvisi") { DispatchQueue.main.async { Avvisi.qui.mostra(a) } }
                    let cambiato = r2 != nota || apri != 0 || nuovo
                    nota = r2
                    if cambiato { sveglie.manda(.cambiato(apri: apri, argomento: r.n("apri_argomento"), nuovo: nuovo)); nuovo = false }
                } catch Muto.spento {
                    (nota, nuovo) = (-1, true)
                    if Motore.chiudo { return }
                    if !avviato { avviato = true; Motore.avvia() }
                    Thread.sleep(forTimeInterval: 0.3)
                } catch {
                    DispatchQueue.main.async { [self] in dice("La porta del motore è occupata da un altro programma: scegline un'altra con THECHAT_PORT.") }
                    Thread.sleep(forTimeInterval: 5)
                }
            }
        }
    }

    /// Porta la vista alla finestra, quando la persona o il motore lo svegliano. Per il resto dorme.
    private func ascolta() {
        var giro = Giro(), detto: (Int64, Int64, Bool)?
        var ultima = ContinuousClock.now - .seconds(1)
        var rileggi = false
        while !Motore.chiudo {
            autoreleasepool {
                // quando arrivano tante novita' insieme se ne disegna una ogni 400 ms; la persona non aspetta mai
                let passato = ultima.duration(to: .now)
                let arrivate = sveglie.prendi(entro: rileggi ? max(0, (.milliseconds(400) - passato) / .seconds(1)) : nil)
                var subito = arrivate.isEmpty, aprire: (Int64, Int64) = (0, 0)
                for x in arrivate {
                    switch x {
                    case .giro(let g): subito = subito || g.subito; giro = g
                    case .cambiato(let apri, let argomento, let nuovo):
                        rileggi = true
                        if nuovo { detto = nil }
                        if apri != 0 { aprire = (apri, argomento) }
                    }
                }
                let ora = (giro.chat, giro.argomento, giro.attiva)
                if detto == nil || detto! != ora, let r = try? Canale.chiedi("/revisione", ["attiva": giro.attiva, "chat": giro.chat, "argomento": giro.argomento]) {
                    detto = ora
                    // una chat chiesta dal terminale puo' arrivare anche di qui
                    if r.n("apri") != 0 { aprire = (r.n("apri"), r.n("apri_argomento")) }
                }
                if aprire.0 != 0 { DispatchQueue.main.async { [self, aprire] in apriDaFuori(aprire.0, aprire.1) } }
                if !subito && (!rileggi || ultima.duration(to: .now) < .milliseconds(400)) { return }
                var corpo: O = ["gruppo": giro.gruppo]
                if giro.chat != 0 { corpo["chat"] = giro.chat; corpo["argomento"] = giro.argomento; corpo["quanti"] = giro.quanti }
                ultima = .now
                if let v = try? Canale.chiedi("/vista", corpo) {
                    rileggi = false
                    DispatchQueue.main.async { [self] in vista = v; disegna() }
                }
            }
        }
    }
}
