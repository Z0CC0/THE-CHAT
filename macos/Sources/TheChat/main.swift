// THE CHAT — la finestra nativa per macOS. Disegna cio' che le dice il motore (`thechat-engine`), e gli manda gli stessi
// comandi del terminale. Qui: la finestra, i menu, l'icona nella barra dei menu, la chiusura.
import AppKit
import SwiftUI

let NOME = "THE CHAT"

/// Il primo clic su una finestra dietro agisce subito, come su Windows.
private final class Ospite: NSHostingView<Radice> { override func acceptsFirstMouse(for e: NSEvent?) -> Bool { true } }

/// Quella di una prova sta fuori dallo schermo: macOS la riporterebbe dentro.
private final class Principale: NSWindow {
    override func constrainFrameRect(_ r: NSRect, to s: NSScreen?) -> NSRect { Prove.inProva ? r : super.constrainFrameRect(r, to: s) }
    override var canBecomeKey: Bool { true }
}

final class Delegato: NSObject, NSApplicationDelegate, NSWindowDelegate {
    private(set) var finestra: NSWindow?
    private var icona: NSStatusItem?
    private var esco = false
    private var bloccato = false
    private var sveglio: NSObjectProtocol?

    /// La finestra e' in primo piano e si vede: non basta che l'app sia attiva, lo schermo puo' essere spento o bloccato.
    var davanti: Bool {
        if let finta = Prove.davanti { return finta }
        guard !Prove.inProva, NSApp.isActive, !bloccato, let f = finestra else { return false }
        return f.isVisible && !f.isMiniaturized && f.occlusionState.contains(.visible)
    }

    func applicationDidFinishLaunching(_ n: Notification) {
        creaFinestra()
        Avvisi.qui.parti()
        // da coperta o nascosta macOS rallenterebbe l'app, e gli avvisi tarderebbero. Il Mac puo' comunque dormire
        sveglio = ProcessInfo.processInfo.beginActivity(options: .userInitiatedAllowingIdleSystemSleep, reason: "messaggi in arrivo")
        let c = NotificationCenter.default
        for x in [NSApplication.didBecomeActiveNotification, NSApplication.didResignActiveNotification, NSWindow.didChangeOcclusionStateNotification, NSWindow.didMiniaturizeNotification, NSWindow.didDeminiaturizeNotification] {
            c.addObserver(forName: x, object: nil, queue: .main) { _ in Finestra.io.sguardo() }
        }
        for (x, si) in [("com.apple.screenIsLocked", true), ("com.apple.screenIsUnlocked", false)] {
            DistributedNotificationCenter.default().addObserver(forName: Notification.Name(x), object: nil, queue: .main) { [self] _ in bloccato = si; Finestra.io.sguardo() }
        }
        NSEvent.addLocalMonitorForEvents(matching: .keyDown) { if self.tasto($0) { return nil }; if $0.window === self.finestra { Scelta.tasto($0) }; return $0 }
        NSEvent.addLocalMonitorForEvents(matching: .leftMouseDown) { Scelta.clic($0); return $0 }
        Finestra.io.parti()
        Prove.parti()
    }

    private func creaFinestra() {
        let f = Principale(contentRect: NSRect(x: 0, y: 0, width: 1280, height: 760), styleMask: [.titled, .closable, .miniaturizable, .resizable, .fullSizeContentView], backing: .buffered, defer: false)
        f.title = NOME
        f.titleVisibility = .hidden
        f.titlebarAppearsTransparent = true
        f.isMovableByWindowBackground = false
        f.backgroundColor = .black
        f.appearance = NSAppearance(named: .darkAqua)
        f.contentMinSize = NSSize(width: 900, height: 600)
        f.isReleasedWhenClosed = false
        f.tabbingMode = .disallowed
        // la misura la da' chi la usa, non il contenuto
        let v = Ospite(rootView: Radice())
        v.sizingOptions = []
        f.contentView = v
        f.delegate = self
        finestra = f
        if Prove.inProva { f.setFrameOrigin(NSPoint(x: -20_000, y: -20_000)); f.orderBack(nil); return }
        f.center()
        mostra()
    }

    @objc func mostra() {
        guard let f = finestra, !Prove.inProva, !esco else { return }
        if let i = icona { NSStatusBar.system.removeStatusItem(i); icona = nil }
        NSApp.setActivationPolicy(.regular)
        if f.isMiniaturized { f.deminiaturize(nil) }
        f.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)
    }

    /// I tasti di cio' che sta sopra la chat: il menu, «Inoltra a», la foto grande. Vero se il tasto e' stato usato.
    private func tasto(_ e: NSEvent) -> Bool {
        let s = Stato.qui
        guard e.window === finestra, !e.modifierFlags.contains(.command) else { return false }
        let esc = e.keyCode == 53
        if s.menu != nil { if esc { s.menu = nil }; return true }
        if !s.inoltra.isEmpty { if esc { s.inoltra = "" }; return esc }
        if s.visore && s.vista == "chat" {
            switch e.keyCode {
            case 53: Finestra.io.chiudiVisore()
            case 49: if s.visoreVideo { Finestra.io.visorePausa() }
            case 123: Finestra.io.altraFoto(-1)
            case 124: Finestra.io.altraFoto(1)
            default: break
            }
            return true   // cio' che si batte non finisce nella casella nascosta sotto
        }
        return false
    }

    // ---- la chiusura

    /// Il pallino rosso: con «Resta collegato» si nasconde nella barra dei menu, altrimenti si chiude tutto.
    func windowShouldClose(_ f: NSWindow) -> Bool {
        if Stato.qui.leva("resta_acceso") { nascondi() } else { NSApp.terminate(nil) }
        return false
    }

    func nascondi() {
        Finestra.io.lascia()   // salva la bozza, e da qui il motore sa che non si guarda piu' nessuna chat
        Finestra.io.smettiDiGuardare()
        finestra?.orderOut(nil)
        if Prove.inProva { return }
        NSApp.setActivationPolicy(.accessory)
        guard icona == nil else { return }
        let i = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength), m = NSMenu()
        i.button?.image = Icona.nuvolette(18)
        i.button?.toolTip = NOME
        m.addItem(withTitle: "Apri \(NOME)", action: #selector(mostra), keyEquivalent: "").target = self
        m.addItem(.separator())
        m.addItem(withTitle: "Esci da \(NOME)", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "")
        i.menu = m
        icona = i
    }

    /// Cmd+Q, «Esci», la fine della sessione: si esce sempre del tutto. La finestra sparisce subito, il motore chiude con garbo.
    func applicationShouldTerminate(_ a: NSApplication) -> NSApplication.TerminateReply {
        if esco { return .terminateCancel }
        esco = true
        Motore.nonRiaccendere()
        let ultime = Finestra.io.ultimeCose()
        finestra?.orderOut(nil)
        if let i = icona { NSStatusBar.system.removeStatusItem(i) }
        Avvisi.qui.togliTutti()
        DispatchQueue.global(qos: .userInitiated).async {
            ultime()
            Motore.spegni()
            // non basta chiedere al giro degli eventi di finire: deve finire il processo
            exit(0)
        }
        return .terminateLater
    }

    // il clic sull'icona del Dock, o l'app aperta di nuovo
    func applicationShouldHandleReopen(_ a: NSApplication, hasVisibleWindows: Bool) -> Bool { mostra(); return true }
    func applicationSupportsSecureRestorableState(_ a: NSApplication) -> Bool { true }
}

private func barraMenu() -> NSMenu {
    let barra = NSMenu()
    func menu(_ titolo: String, _ voci: [(String, Selector, String)?]) {
        let v = NSMenuItem(), m = NSMenu(title: titolo)
        for x in voci { if let x { m.addItem(withTitle: x.0, action: x.1, keyEquivalent: x.2) } else { m.addItem(.separator()) } }
        v.submenu = m
        barra.addItem(v)
    }
    menu(NOME, [("Nascondi \(NOME)", #selector(NSApplication.hide(_:)), "h"), nil, ("Esci da \(NOME)", #selector(NSApplication.terminate(_:)), "q")])
    // senza questo, nei campi non funzionano Cmd+C e Cmd+V
    menu("Modifica", [("Annulla", Selector(("undo:")), "z"), ("Ripristina", Selector(("redo:")), "Z"), nil, ("Taglia", #selector(NSText.cut(_:)), "x"), ("Copia", #selector(NSText.copy(_:)), "c"),
                      ("Incolla", #selector(NSText.paste(_:)), "v"), ("Seleziona tutto", #selector(NSText.selectAll(_:)), "a")])
    menu("Finestra", [("Contrai", #selector(NSWindow.performMiniaturize(_:)), "m"), ("Chiudi", #selector(NSWindow.performClose(_:)), "w")])
    return barra
}

signal(SIGPIPE, SIG_IGN)
let app = NSApplication.shared
let delegato = Delegato()
app.delegate = delegato
app.setActivationPolicy(Prove.inProva ? .accessory : .regular)
app.mainMenu = barraMenu()
app.run()
