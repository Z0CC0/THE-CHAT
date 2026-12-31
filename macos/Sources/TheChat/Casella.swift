// LA CASELLA PER SCRIVERE: Invio manda, Maiusc+Invio va a capo, cresce fino a cinque righe. Una `NSTextView`: un `TextField`
// non distingue Invio da chi sta componendo un accento o un carattere.
import AppKit
import SwiftUI

struct Casella: NSViewRepresentable {
    @Bindable var s = Stato.qui
    @Binding var alto: CGFloat
    @Binding var fuoco: Bool
    static weak var qui: NSTextView?

    final class Testo: NSTextView {
        var cambiaFuoco: (Bool) -> Void = { _ in }
        override func becomeFirstResponder() -> Bool { let b = super.becomeFirstResponder(); if b { cambiaFuoco(true) }; return b }
        override func resignFirstResponder() -> Bool { let b = super.resignFirstResponder(); if b { cambiaFuoco(false) }; return b }
    }

    final class Cio: NSObject, NSTextViewDelegate {
        var su: Casella
        var fuoco = -1, aperta = ""
        init(_ c: Casella) { su = c }
        func textDidChange(_ n: Notification) {
            guard let t = n.object as? NSTextView else { return }
            if !t.hasMarkedText() { su.s.bozza = t.string }
            misura(t)
        }
        func textView(_ t: NSTextView, doCommandBy c: Selector) -> Bool {
            switch c {
            case #selector(NSResponder.insertNewline(_:)):
                if t.hasMarkedText() { return false }
                if NSApp.currentEvent?.modifierFlags.contains(.shift) == true { t.insertNewlineIgnoringFieldEditor(nil) } else { su.s.bozza = t.string; Finestra.io.invia() }
                return true
            case #selector(NSResponder.cancelOperation(_:)), #selector(NSStandardKeyBindingResponding.complete(_:)): return true
            default: return false
            }
        }
        func misura(_ t: NSTextView) {
            guard let l = t.layoutManager, let c = t.textContainer else { return }
            l.ensureLayout(for: c)
            let h = min(max(ceil(l.usedRect(for: c).height) + 22, 40), 118)
            if h != su.alto { DispatchQueue.main.async { [self] in su.alto = h; t.scrollRangeToVisible(t.selectedRange()) } }
        }
    }
    func makeCoordinator() -> Cio { Cio(self) }

    func makeNSView(context: Context) -> NSScrollView {
        let v = NSScrollView(), spazio = NSTextStorage(), l = NSLayoutManager(), c = NSTextContainer(size: NSSize(width: 100, height: CGFloat.greatestFiniteMagnitude))
        spazio.addLayoutManager(l)
        l.addTextContainer(c)
        c.widthTracksTextView = true
        c.lineFragmentPadding = 0
        let t = Testo(frame: .zero, textContainer: c)
        t.delegate = context.coordinator
        t.font = Carattere.ns(14)
        t.textColor = NSColor(Tema.testo)
        t.insertionPointColor = NSColor(Tema.testo)
        t.selectedTextAttributes = [.backgroundColor: NSColor(white: 1, alpha: 0.25), .foregroundColor: NSColor.white]
        t.typingAttributes = [.font: Carattere.ns(14), .foregroundColor: NSColor(Tema.testo)]
        t.drawsBackground = false
        t.isRichText = false
        t.allowsUndo = true
        // si manda cio' che si scrive: niente virgolette e trattini cambiati da soli
        t.isAutomaticQuoteSubstitutionEnabled = false
        t.isAutomaticDashSubstitutionEnabled = false
        t.isAutomaticTextReplacementEnabled = false
        t.isAutomaticSpellingCorrectionEnabled = false
        t.isContinuousSpellCheckingEnabled = false
        t.inlinePredictionType = .no
        t.textContainerInset = .zero
        t.isVerticallyResizable = true
        t.isHorizontallyResizable = false
        t.autoresizingMask = [.width]
        t.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        t.setAccessibilityLabel("Scrivi un messaggio")
        t.cambiaFuoco = { si in DispatchQueue.main.async { fuoco = si } }
        Casella.qui = t
        v.documentView = t
        v.drawsBackground = false
        v.hasVerticalScroller = false
        v.verticalScrollElasticity = .none
        v.automaticallyAdjustsContentInsets = false
        return v
    }

    func updateNSView(_ v: NSScrollView, context: Context) {
        guard let t = v.documentView as? Testo else { return }
        let c = context.coordinator
        c.su = self
        if t.string != s.bozza && !t.hasMarkedText() {
            t.string = s.bozza
            t.setSelectedRange(NSRange(location: (s.bozza as NSString).length, length: 0))
            t.undoManager?.removeAllActions(withTarget: t)
        }
        c.misura(t)
        if c.fuoco != s.fuoco || c.aperta != s.aperta {
            (c.fuoco, c.aperta) = (s.fuoco, s.aperta)
            DispatchQueue.main.async { t.window?.makeFirstResponder(t) }
        }
    }
}
