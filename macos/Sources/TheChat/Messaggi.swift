// I MESSAGGI: dal basso, e l'ultimo resta in vista. In fondo si resta in fondo; leggendo piu' su non ci si muove; chiedendone
// di piu' vecchi resta fermo cio' che si legge. SwiftUI disegna, ma dove si e' lo decide questa `NSScrollView`: dopo ogni
// cambio ritrova il messaggio che si stava leggendo e lo rimette dov'era, nello stesso passaggio, senza salti.
import AppKit
import SwiftUI

/// Le parti di un fumetto: la sua larghezza la decide la piu' larga (`ui/conversazione.slint`, `Fumetto`).
private struct Parti: Layout {
    enum Parte { case riga(CGFloat), foto, scheda, testo, ora }
    struct Quale: LayoutValueKey { static let defaultValue = Parte.testo }
    let massimo: CGFloat       // compresi i margini
    let siVede: Bool
    let coda: CGFloat          // quanto l'ora chiede oltre se stessa: 12, e 20 nei miei, meno le spunte gia' disegnate

    private func misura(_ v: Subviews) -> (largo: CGFloat, alto: CGFloat, testo: CGFloat, ora: CGSize) {
        let ora = v.first { if case .ora = $0[Quale.self] { true } else { false } }?.sizeThatFits(.unspecified) ?? .zero
        var largo: CGFloat = 0
        for x in v {
            let suo = x.sizeThatFits(.unspecified).width
            switch x[Quale.self] {
            case .ora: break
            case .testo: if !siVede { largo = max(largo, suo + ora.width + coda) }
            case .riga(let tetto): largo = max(largo, min(suo, tetto))
            case .foto, .scheda: largo = max(largo, suo)
            }
        }
        largo = min(massimo - 28, ceil(largo))
        var alto: CGFloat = 0, testo: CGFloat = 0
        for x in v {
            switch x[Quale.self] {
            case .ora: break
            case .testo: testo = max(ceil(x.sizeThatFits(ProposedViewSize(width: max(1, largo - 12 - ora.width), height: nil)).height), ceil(ora.height)); alto += testo
            default: alto += x.sizeThatFits(ProposedViewSize(width: largo, height: nil)).height
            }
        }
        return (largo, alto, testo, ora)
    }
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize { let m = misura(subviews); return CGSize(width: m.largo + 28, height: m.alto + 20) }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        let m = misura(subviews), x = b.minX + 14
        var y = b.minY + 10
        for v in subviews {
            switch v[Quale.self] {
            case .testo: v.place(at: CGPoint(x: x, y: y), proposal: ProposedViewSize(width: max(1, m.largo - 12 - m.ora.width), height: m.testo)); y += m.testo
            case .ora: v.place(at: CGPoint(x: x + m.largo, y: y), anchor: .bottomTrailing, proposal: .unspecified)   // subito dopo il testo
            default:
                let p = ProposedViewSize(width: m.largo, height: nil)
                v.place(at: CGPoint(x: x, y: y), proposal: p)
                y += v.sizeThatFits(p).height
            }
        }
    }
}
private extension View { func parte(_ p: Parti.Parte) -> some View { layoutValue(key: Parti.Quale.self, value: p) } }

private struct RiquadroFoto: View {
    let m: Messaggio, largo: CGFloat
    var s = Stato.qui
    var body: some View {
        let gira = s.gira == m.id
        ZStack {
            Tema.velo07
            if gira { Schermo(cosa: .gif).id(s.giraFile) } else {
                if let f = m.foto { Image(nsImage: f).resizable().interpolation(.high).scaledToFit() }
                if !m.segno.isEmpty {
                    Text(m.segno).font(.inter(12.5, 700)).foregroundStyle(Tema.bianco).fixedSize().padding(.horizontal, 12).frame(minWidth: 44).frame(height: 32).background(Capsule().fill(Tema.sopraFoto))
                }
            }
        }
        .frame(width: largo, height: max(60, largo * m.rapporto)).tagliata(Tema.raggioP)
    }
}

/// IL TESTO SCELTO COL MOUSE. Lo tiene una `NSTextView` di macOS che non si scrive: finche' ha lei il cursore Cmd+C copia quel
/// pezzo. Senza niente di scelto, o appena si batte un tasto, il cursore torna alla casella: cliccare un messaggio non lo toglie.
enum Scelta {
    private static var vista: NSTextView? { (delegato.finestra?.firstResponder as? NSTextView).flatMap { $0.isEditable ? nil : $0 } }
    static var testo: String { vista.map { ($0.string as NSString).substring(with: $0.selectedRange()) } ?? "" }
    /// Cio' che copia il menu aperto in quel punto della finestra: il pezzo scelto, se il punto ci sta sopra.
    static func a(_ p: CGPoint) -> String {
        guard let v = vista, let alto = v.window?.contentView?.bounds.height, v.visibleRect.contains(v.convert(NSPoint(x: p.x, y: alto - p.y), from: nil)) else { return "" }
        return testo
    }
    static func lascia() { if vista != nil, let c = Casella.qui, c.window === delegato.finestra { c.window?.makeFirstResponder(c) } }

    /// Un clic: quando e' finito, se non ha scelto niente il cursore torna alla casella.
    static func clic(_ e: NSEvent) {
        guard e.window === delegato.finestra, Stato.qui.menu == nil, !e.modifierFlags.contains(.control) else { return }
        let prima = vista, fuori = prima.map { !$0.visibleRect.contains($0.convert(e.locationInWindow, from: nil)) } ?? false
        // solo nel modo normale: mentre si trascina, AppKit gira in un altro
        RunLoop.main.perform(inModes: [.default]) { if vista != nil && (testo.isEmpty || (fuori && vista === prima)) { lascia() } }
    }
    static func tasto(_ e: NSEvent) {
        let m = e.modifierFlags.intersection([.command, .control])
        guard vista != nil, let c = e.charactersIgnoringModifiers?.unicodeScalars.first else { return }
        let scrive = m.isEmpty && c.value >= 0x20 && c.value != 0x7f && !(0xf700...0xf8ff).contains(c.value)
        if scrive || (m == .command && c == "v") { lascia() }
    }
}

private struct Fumetto: View, Equatable {
    let m: Messaggio, largo: CGFloat
    static func == (a: Fumetto, b: Fumetto) -> Bool { a.m == b.m && a.largo == b.largo }

    private func apri() { Finestra.io.suMessaggio(Int64(m.id) ?? 0, "apri") }

    var body: some View {
        let scheda = !m.file.isEmpty && !m.siVede
        let spunte: CGFloat = m.stato == 2 || m.stato == 3 ? 20 : 0
        // mai piu' alta di 360: una foto in piedi si stringe
        let fotoLarga = min(320, largo * 0.6 - 28, 360 / max(0.1, m.rapporto))
        Parti(massimo: floor(largo * 0.6), siVede: m.siVede, coda: 12 + (m.mio ? 20 : 0) - spunte) {
            if !m.autore.isEmpty { Riga(m.autore, Tema.testoFioco, 12, 700).frame(height: 18, alignment: .top).parte(.riga(.infinity)) }
            if !m.risposta.isEmpty {
                Riga(m.risposta, Tema.testoFioco, 12).padding(.leading, 10).frame(height: 22, alignment: .top)
                    .overlay(alignment: .topLeading) { Rectangle().fill(Tema.rosso).frame(width: 2, height: 15).padding(.top, 1) }.parte(.riga(320))
            }
            if m.siVede {
                Tocco(fai: apri) { _, _ in RiquadroFoto(m: m, largo: fotoLarga) }.padding(.bottom, 8).parte(.foto)
                    .accessibilityLabel("\(m.file) \(m.segno)")
            }
            if scheda {
                // UN DOCUMENTO: il tipo (o la sua prima pagina), il nome, quanto pesa e cosa fa il clic
                Tocco(fai: apri) { _, _ in
                    HStack(alignment: .top, spacing: 12) {
                        ZStack {
                            Tema.velo14
                            if let f = m.foto { Image(nsImage: f).resizable().interpolation(.high).scaledToFill().frame(width: 40, height: 40) }
                            else { Text(m.estensione).font(.inter(m.estensione.count > 4 ? 9 : 11, 700)).foregroundStyle(Tema.bianco) }
                        }
                        .frame(width: 40, height: 40).tagliata(Tema.raggio)
                        VStack(alignment: .leading, spacing: 3) { Riga(m.file, Tema.testo, 13, 700); Riga(m.sottoFile, Tema.testoFioco, 12) }.padding(.top, 2)
                    }
                    .frame(height: 48, alignment: .topLeading)
                }
                .parte(.scheda)
            }
            Text(m.testo.isEmpty ? " " : m.testo).font(.inter(14)).foregroundStyle(Tema.testo).frame(maxWidth: .infinity, alignment: .topLeading).fixedSize(horizontal: false, vertical: true)
                .textSelection(.enabled).tint(Tema.scelto).parte(.testo)
            HStack(spacing: 5) {
                Text(m.ora).font(.ore()).foregroundStyle(m.stato == 4 ? Tema.rossoErrore : Tema.testoFioco)
                if m.stato == 2 { Tratto(icona: .spunta, misura: 15, colore: Tema.testoFioco) }
                if m.stato == 3 { Tratto(icona: .spunte, misura: 15, colore: Tema.testoFioco) }
            }
            .fixedSize().parte(.ora)
            if !m.reazioni.isEmpty { Riga(m.reazioni, Tema.testoFioco, 12).frame(height: 22, alignment: .bottom).parte(.riga(.infinity)) }
        }
        .fondo(m.mio ? Tema.velo10 : .clear, Tema.raggioM)
        .bordo(m.stato == 4 ? Tema.rossoErrore : m.mio ? .clear : Tema.filoPillola, Tema.raggioM)
        .overlay { Destro { p in let s = Stato.qui; s.detto = nil; s.menuDove = p; s.menuScelto = Scelta.a(p); s.menu = .messaggio(m) } }
        .frame(maxWidth: .infinity, alignment: m.mio ? .trailing : .leading)
    }
}

/// Dove sta ogni messaggio: lo scrive la colonna mentre si dispone, lo legge chi scorre.
private final class Posizioni { var y: [String: CGFloat] = [:] }

private struct Colonna: Layout {
    let dove: Posizioni
    struct Nome: LayoutValueKey { static let defaultValue = "" }
    struct Cache { var largo: CGFloat = -1; var alti: [CGFloat] = [] }
    func makeCache(subviews: Subviews) -> Cache { Cache() }
    func updateCache(_ c: inout Cache, subviews: Subviews) { c = Cache() }
    private func alti(_ v: Subviews, _ largo: CGFloat, _ c: inout Cache) -> [CGFloat] {
        if c.largo != largo || c.alti.count != v.count { c = Cache(largo: largo, alti: v.map { ceil($0.sizeThatFits(ProposedViewSize(width: largo, height: nil)).height) }) }
        return c.alti
    }
    func sizeThatFits(proposal p: ProposedViewSize, subviews: Subviews, cache: inout Cache) -> CGSize {
        let largo = p.width ?? 600, a = alti(subviews, largo, &cache)
        return CGSize(width: largo, height: a.reduce(0, +) + 8 * CGFloat(max(0, a.count - 1)))
    }
    func placeSubviews(in b: CGRect, proposal: ProposedViewSize, subviews: Subviews, cache: inout Cache) {
        var y = b.minY
        dove.y.removeAll(keepingCapacity: true)
        for (v, a) in zip(subviews, alti(subviews, b.width, &cache)) {
            dove.y[v[Nome.self]] = y - b.minY
            v.place(at: CGPoint(x: b.minX, y: y), proposal: ProposedViewSize(width: b.width, height: a))
            y += a + 8
        }
    }
}

private struct ElencoMessaggi: View {
    let messaggi: [Messaggio], largo: CGFloat, dove: Posizioni
    var body: some View {
        Colonna(dove: dove) {
            ForEach(messaggi) { m in
                VStack(spacing: 8) {
                    if !m.giorno.isEmpty { Riga(m.giorno, Tema.testoSpento, 12).frame(height: 24) }
                    Fumetto(m: m, largo: largo - 40).equatable()
                }
                .layoutValue(key: Colonna.Nome.self, value: m.id)
            }
        }
        .padding(20).frame(width: largo).ignoresSafeArea()
    }
}

final class Scorrevole: NSScrollView {
    private final class Dentro: NSView { override var isFlipped: Bool { true } }
    private let dentro = Dentro()
    private let dove = Posizioni()
    private var ospite: NSHostingController<ElencoMessaggi>!
    private var messaggi: [Messaggio] = []
    private var altri = false
    private var attaccata = true
    private var chiesti = false
    /// I messaggi in vista, e quanto distano dal bordo alto: il primo che c'e' ancora fa da ancora.
    private var ancore: [(id: String, scarto: CGFloat)] = []
    private var mio = false
    private var misura = NSSize.zero

    override init(frame: NSRect) {
        super.init(frame: frame)
        drawsBackground = false
        hasVerticalScroller = false
        hasHorizontalScroller = false
        horizontalScrollElasticity = .none
        automaticallyAdjustsContentInsets = false
        contentView = NSClipView()
        contentView.drawsBackground = false
        ospite = NSHostingController(rootView: ElencoMessaggi(messaggi: [], largo: 600, dove: dove))
        ospite.sizingOptions = []
        ospite.view.wantsLayer = true
        dentro.addSubview(ospite.view)
        documentView = dentro
        contentView.postsBoundsChangedNotifications = true
        NotificationCenter.default.addObserver(self, selector: #selector(scorsa), name: NSView.boundsDidChangeNotification, object: contentView)
    }
    required init?(coder: NSCoder) { nil }

    var stato: String { "alto=\(Int(dentro.frame.height)) y=\(Int(contentView.bounds.minY)) vista=\(Int(contentView.bounds.height)) attaccata=\(attaccata) messaggi=\(messaggi.count) ancora=\(ancore.first.map { "\($0.id)@\(Int($0.scarto))" } ?? "-")" }

    func mostra(_ m: [Messaggio], altri: Bool) {
        self.altri = altri
        if m == messaggi { return }
        if m.first?.id != messaggi.first?.id || !altri { chiesti = false }
        messaggi = m
        disponi()
    }

    /// Dov'e' un messaggio nella finestra, dall'alto; per le prove.
    func dovE(_ id: String) -> NSRect? {
        guard let i = messaggi.firstIndex(where: { $0.id == id }), dove.y[id] != nil, let alto = window?.contentView?.bounds.height else { return nil }
        let y = cima(id), sotto = i + 1 < messaggi.count ? cima(messaggi[i + 1].id) - 8 : ospite.view.frame.maxY - 20
        let r = dentro.convert(NSRect(x: 20, y: y, width: bounds.width - 40, height: sotto - y), to: nil)
        return NSRect(x: r.minX, y: alto - r.maxY, width: r.width, height: r.height)
    }

    /// La rotella, per le prove: come la persona, non come `vai`.
    func scorri(_ quanto: CGFloat) {
        contentView.scroll(to: NSPoint(x: 0, y: min(max(0, contentView.bounds.minY - quanto), max(0, dentro.frame.height - contentView.bounds.height))))
        reflectScrolledClipView(contentView)
    }

    /// Un'altra chat, o un messaggio appena mandato.
    func inFondo() { attaccata = true; chiesti = false; vai(.greatestFiniteMagnitude) }

    override func setFrameSize(_ n: NSSize) { super.setFrameSize(n); if n != misura { misura = n; disponi() } }

    private func disponi() {
        let largo = floor(bounds.width), vista = bounds.height
        guard largo > 100, vista > 0 else { return }
        mio = true
        ospite.rootView = ElencoMessaggi(messaggi: messaggi, largo: largo, dove: dove)
        let alto = ceil(ospite.sizeThatFits(in: CGSize(width: largo, height: .greatestFiniteMagnitude)).height)
        dentro.setFrameSize(NSSize(width: largo, height: max(vista, alto)))
        // pochi messaggi stanno in basso
        ospite.view.frame = NSRect(x: 0, y: max(0, vista - alto), width: largo, height: alto)
        ospite.view.layoutSubtreeIfNeeded()
        mio = false
        if attaccata { vai(.greatestFiniteMagnitude) }
        else if let a = ancore.first(where: { dove.y[$0.id] != nil }) { vai(cima(a.id) - a.scarto) }
        else { vai(contentView.bounds.minY) }
    }

    private func cima(_ id: String) -> CGFloat { ospite.view.frame.minY + 20 + (dove.y[id] ?? 0) }

    private func vai(_ y: CGFloat) {
        mio = true
        contentView.scroll(to: NSPoint(x: 0, y: min(max(0, y), max(0, dentro.frame.height - contentView.bounds.height))))
        reflectScrolledClipView(contentView)
        mio = false
        ricorda()
    }

    private func ricorda() {
        let v = contentView.bounds
        ancore = messaggi.map { ($0.id, cima($0.id) - v.minY) }.filter { $0.1 > -0.5 && $0.1 < v.height }
        // un messaggio piu' alto della vista: la sua cima e' fuori, ma e' quello che si legge
        if ancore.isEmpty, let m = messaggi.last(where: { cima($0.id) <= v.minY }) { ancore = [(m.id, cima(m.id) - v.minY)] }
    }

    @objc private func scorsa() {
        if mio || contentView.bounds.height != bounds.height { return }
        let v = contentView.bounds
        attaccata = dentro.frame.height - v.maxY < 8
        ricorda()
        Stato.qui.detto = nil
        if v.minY < 40 && !attaccata && altri && !chiesti { chiesti = true; Finestra.io.piuVecchi() }
    }
}

struct Messaggi: NSViewRepresentable {
    var s = Stato.qui
    final class Cio { var aperta = "", giu = 0 }
    func makeCoordinator() -> Cio { Cio() }
    func makeNSView(context: Context) -> Scorrevole { let v = Scorrevole(frame: .zero); Prove.scorrevole = v; return v }
    func updateNSView(_ v: Scorrevole, context c: Context) {
        if c.coordinator.aperta != s.aperta || c.coordinator.giu != s.giu { (c.coordinator.aperta, c.coordinator.giu) = (s.aperta, s.giu); v.inFondo() }
        v.mostra(s.messaggi, altri: s.altriVecchi)
    }
}
