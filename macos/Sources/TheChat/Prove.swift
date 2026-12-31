// PROVE, senza mostrare la finestra (sta fuori dallo schermo, e non fa rumore): `--gesti "<ms>:<gesto>:<cosa>;…"`, l'ultimo e' `esci:`.
// clic:x,y  destro:x,y  trascina:x,y,x,y  sopra:x,y  rotella:x,y,quanto  tasti:testo  invio:  a-capo:  esc:  cancella:  spazio:  freccia:destra  allega:file
// Con `--gesti -` i gesti arrivano da stdin, una riga l'uno e senza i millisecondi: cosi' li manda `prove/finestra.py`.
// stato: (cio' che la finestra mostra, in JSON)  dove:id (un messaggio: alto e altezza nella finestra)  avviso:chat,argomento (il suo clic)
// davanti:si  misura:1280x760  foto:file.png  dice:nome  video:  nascondi:  esci:
// Cio' che uscirebbe dall'app (aprire un file, copiare, un avviso) non succede: si scrive una riga su stdout.
import AVFoundation
import AppKit

enum Prove {
    static let inProva = CommandLine.arguments.contains("--gesti")
    /// Per provare cio' che succede solo con la finestra davanti: quella di una prova non lo e' mai.
    static var davanti: Bool?
    static weak var scorrevole: Scorrevole?
    static weak var schermo: AVPlayerLayer?   // `foto` non lo cattura: lo dice `video:`

    static func annota(_ cosa: String, _ v: String) -> Bool {
        if inProva { print("\(cosa): \(v)"); fflush(stdout) }
        return inProva
    }

    static func parti() {
        guard let i = CommandLine.arguments.firstIndex(of: "--gesti"), CommandLine.arguments.indices.contains(i + 1) else { return }
        if CommandLine.arguments[i + 1] == "-" {
            Thread.detachNewThread {
                while let r = readLine() {
                    let p = r.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false).map(String.init)
                    DispatchQueue.main.async { fai(p[0], p.count > 1 ? p[1] : "") }
                }
                DispatchQueue.main.async { NSApp.terminate(nil) }   // chi provava non c'e' piu'
            }
            return
        }
        for g in CommandLine.arguments[i + 1].split(separator: ";") {
            let p = g.trimmingCharacters(in: .whitespaces).split(separator: ":", maxSplits: 2, omittingEmptySubsequences: false).map(String.init)
            guard p.count >= 2, let ms = Int(p[0]) else { print("gesto non capito: \(g)"); continue }
            DispatchQueue.main.asyncAfter(deadline: .now() + .milliseconds(ms)) { fai(p[1], p.count > 2 ? p[2] : "") }
        }
    }

    private static func topo(_ t: NSEvent.EventType, _ x: CGFloat, _ y: CGFloat) {
        guard let f = delegato.finestra, let v = f.contentView, let e = NSEvent.mouseEvent(with: t, location: NSPoint(x: x, y: v.bounds.height - y), modifierFlags: [], timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: f.windowNumber, context: nil, eventNumber: 0, clickCount: t == .mouseMoved ? 0 : 1, pressure: 1) else { return }
        NSApp.postEvent(e, atStart: false)
    }

    private static func tasto(_ codice: UInt16, _ testo: String, _ m: NSEvent.ModifierFlags = []) {
        guard let f = delegato.finestra else { return }
        for t in [NSEvent.EventType.keyDown, .keyUp] {
            if let e = NSEvent.keyEvent(with: t, location: .zero, modifierFlags: m, timestamp: ProcessInfo.processInfo.systemUptime, windowNumber: f.windowNumber, context: nil, characters: testo, charactersIgnoringModifiers: testo, isARepeat: false, keyCode: codice) { NSApp.postEvent(e, atStart: false) }
        }
    }

    /// Cio' che la finestra sta disegnando, tasti di sistema compresi, un punto per pixel (due con `THECHAT_FOTO_DOPPIA`).
    private static func foto(_ file: String) {
        guard let v = delegato.finestra?.contentView?.superview else { return }
        let k = ProcessInfo.processInfo.environment["THECHAT_FOTO_DOPPIA"] == nil ? 1 : 2
        guard let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(v.bounds.width) * k, pixelsHigh: Int(v.bounds.height) * k, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0) else { return }
        r.size = v.bounds.size
        v.cacheDisplay(in: v.bounds, to: r)
        do { try r.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: file)) } catch { print("foto: \(error.localizedDescription)") }
    }

    private static func stato() -> String {
        let s = Stato.qui
        let o: [String: Any] = ["servizio": s.servizio, "vista": s.vista, "passo": s.passo, "errore": s.passoErrore, "qr": s.qr != nil, "luogo": s.luogo, "vuoto": s.elencoVuoto, "archiviate": s.archiviate, "ridotta": s.barraRidotta,
            "chat": s.chat.map { ["id": $0.id, "nome": $0.nome, "ultimo": $0.ultimo, "bozza": $0.bozza, "non_letti": $0.nonLetti, "fissata": $0.fissata, "silenziata": $0.silenziata] as [String: Any] },
            "aperta": s.aperta, "nome": s.apertaNome, "sotto": s.apertaSotto, "scrive": s.bozza, "sopra": s.sopraCasella, "avviso": s.avviso, "menu": s.menu != nil, "inoltra": s.inoltraChat.map(\.nome), "gira": s.gira, "scelto": Scelta.testo, "cursore": (delegato.finestra?.firstResponder as? NSTextView)?.isEditable == true, "visto": s.visore,
            "pronto": s.visorePronto, "video": s.visoreVideo, "corre": s.visoreCorre, "tempo": s.visoreTempo, "spazio": s.spazio, "leve": s.leve,
            "messaggi": s.messaggi.map { ["id": $0.id, "testo": $0.testo, "mio": $0.mio, "autore": $0.autore, "risposta": $0.risposta, "file": $0.file, "sotto": $0.sottoFile, "segno": $0.segno, "foto": $0.foto != nil, "ora": $0.ora, "stato": $0.stato, "reazioni": $0.reazioni, "fissato": $0.fissato] as [String: Any] }]
        return (try? JSONSerialization.data(withJSONObject: o)).map { String(decoding: $0, as: UTF8.self) } ?? "{}"
    }

    private static func fai(_ tipo: String, _ cosa: String) {
        let n = cosa.split(whereSeparator: { ",x".contains($0) }).compactMap { Double($0).map { CGFloat($0) } }
        switch (tipo, n.count) {
        case ("clic", 2): topo(.mouseMoved, n[0], n[1]); topo(.leftMouseDown, n[0], n[1]); topo(.leftMouseUp, n[0], n[1])
        case ("trascina", 4):
            topo(.leftMouseDown, n[0], n[1])
            for i in 1...8 { let k = CGFloat(i) / 8; topo(.leftMouseDragged, n[0] + (n[2] - n[0]) * k, n[1] + (n[3] - n[1]) * k) }
            topo(.leftMouseUp, n[2], n[3])
        case ("destro", 2): topo(.rightMouseDown, n[0], n[1]); topo(.rightMouseUp, n[0], n[1])
        case ("sopra", 2): topo(.mouseMoved, n[0], n[1])
        case ("rotella", 3): scorrevole?.scorri(n[2])
        case ("tasti", _): for c in cosa { tasto(0, String(c)) }
        case ("invio", _): tasto(36, "\r")
        case ("a-capo", _): tasto(36, "\r", .shift)
        case ("esc", _): tasto(53, "\u{1b}")
        case ("cancella", _): tasto(51, "\u{7f}")
        case ("spazio", _): tasto(49, " ")
        case ("freccia", _): tasto(cosa == "destra" ? 124 : 123, cosa == "destra" ? "\u{f703}" : "\u{f702}", [.function, .numericPad])
        case ("allega", _): Finestra.io.mettiSopra(.file(URL(fileURLWithPath: cosa)))
        case ("davanti", _): davanti = cosa == "si"; Finestra.io.sguardo()
        case ("misura", 2): delegato.finestra?.setContentSize(NSSize(width: n[0], height: n[1]))
        case ("foto", _): foto(cosa)
        case ("dice", _): _ = annota(cosa.isEmpty ? "scorre" : cosa, scorrevole?.stato ?? "-")
        case ("stato", _): _ = annota("stato", stato())
        case ("dove", _): _ = annota("dove", scorrevole?.dovE(cosa).map { "\(Int($0.minY)) \(Int($0.height))" } ?? "-")
        case ("avviso", 2): Finestra.io.apriDaFuori(Int64(n[0]), Int64(n[1]))
        case ("video", _): _ = annota("video", schermo.map { "quadri=\($0.isReadyForDisplay) dove=\($0.videoRect.integral) tempo=\(String(format: "%.1f", $0.player?.currentTime().seconds ?? -1)) muto=\($0.player?.isMuted ?? false)" } ?? "-")
        case ("nascondi", _): delegato.nascondi()
        case ("esci", _): NSApp.terminate(nil)
        default: print("gesto non capito: \(tipo):\(cosa)")
        }
    }
}
