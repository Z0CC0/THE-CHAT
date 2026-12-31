// I PEZZI COMUNI, come `ui/comuni.slint`: contatore, leva, campo, tasto, tondo, cartellino. E cio' che SwiftUI non ha:
// il tasto destro, e un posto che resta sempre dentro la finestra.
import AppKit
import SwiftUI

/// Un'area che si clicca; `dentro` riceve se il mouse e' sopra e se e' premuta.
struct Tocco<C: View>: View {
    var fermo = false
    let fai: () -> Void
    @ViewBuilder let dentro: (_ sopra: Bool, _ giu: Bool) -> C
    @State private var sopra = false
    var body: some View {
        Button(action: fai) { EmptyView() }
            .buttonStyle(Stile(sopra: sopra && !fermo, dentro: dentro))
            .disabled(fermo)
            .focusable(false)
            .focusEffectDisabled()
            .onHover { sopra = $0 }
            .pointerStyle(fermo ? nil : .link)
    }
    struct Stile: ButtonStyle {
        let sopra: Bool
        let dentro: (Bool, Bool) -> C
        func makeBody(configuration c: Configuration) -> some View { dentro(sopra, c.isPressed).contentShape(Rectangle()) }
    }
}

/// Il tasto destro (o ctrl e clic) su una vista: dice dove, nella finestra. Ogni altro gesto passa a cio' che c'e' sotto.
struct Destro: NSViewRepresentable {
    let fai: (CGPoint) -> Void
    final class Vista: NSView {
        var fai: (CGPoint) -> Void = { _ in }
        override func hitTest(_ p: NSPoint) -> NSView? {
            guard let e = NSApp.currentEvent, e.type == .rightMouseDown || (e.type == .leftMouseDown && e.modifierFlags.contains(.control)) else { return nil }
            return super.hitTest(p)
        }
        override func acceptsFirstMouse(for e: NSEvent?) -> Bool { true }
        override func rightMouseDown(with e: NSEvent) { fai(CGPoint(x: e.locationInWindow.x, y: (window?.contentView?.bounds.height ?? 0) - e.locationInWindow.y)) }
        override func mouseDown(with e: NSEvent) { rightMouseDown(with: e) }
    }
    func makeNSView(context: Context) -> Vista { let v = Vista(); v.fai = fai; return v }
    func updateNSView(_ v: Vista, context: Context) { v.fai = fai }
}

/// Copre la finestra dietro un menu: un clic, o la rotella, e chiude.
struct Coperta: NSViewRepresentable {
    var rotella = true
    let fai: () -> Void
    final class Vista: NSView {
        var fai: () -> Void = {}
        var rotella = true
        override func acceptsFirstMouse(for e: NSEvent?) -> Bool { true }
        override func mouseDown(with e: NSEvent) { fai() }
        override func rightMouseDown(with e: NSEvent) { fai() }
        override func scrollWheel(with e: NSEvent) { if rotella { fai() } }
    }
    func makeNSView(context: Context) -> Vista { let v = Vista(); v.fai = fai; v.rotella = rotella; return v }
    func updateNSView(_ v: Vista, context: Context) { v.fai = fai; v.rotella = rotella }
}

/// Mette una vista in un punto, sempre tutta dentro la finestra.
struct Ancorato: Layout {
    let dove: CGPoint
    var margine: CGFloat = 8
    func sizeThatFits(proposal p: ProposedViewSize, subviews: Subviews, cache: inout ()) -> CGSize { p.replacingUnspecifiedDimensions() }
    func placeSubviews(in b: CGRect, proposal p: ProposedViewSize, subviews: Subviews, cache: inout ()) {
        for v in subviews {
            let m = v.sizeThatFits(.unspecified)
            v.place(at: CGPoint(x: b.minX + max(margine, min(dove.x, b.width - m.width - margine)), y: b.minY + max(margine, min(dove.y, b.height - m.height - margine))), proposal: ProposedViewSize(m))
        }
    }
}

/// Il cartellino che compare fermandosi sopra.
struct Detto: ViewModifier {
    let testo: String
    @State private var attesa: DispatchWorkItem?
    @State private var dove = CGPoint.zero
    func body(content: Content) -> some View {
        content.onContinuousHover(coordinateSpace: .global) { f in
            switch f {
            case .active(let p):
                dove = p
                if attesa != nil || testo.isEmpty { return }
                let a = DispatchWorkItem { if Stato.qui.menu == nil { Stato.qui.detto = Cartellino(testo: testo, dove: CGPoint(x: dove.x + 8, y: dove.y + 18)) } }
                attesa = a
                DispatchQueue.main.asyncAfter(deadline: .now() + 0.5, execute: a)
            case .ended: via()
            }
        }
        .simultaneousGesture(TapGesture().onEnded { via() })
        .onDisappear { via() }
    }
    private func via() { attesa?.cancel(); attesa = nil; if Stato.qui.detto?.testo == testo { Stato.qui.detto = nil } }
}
extension View { func detto(_ t: String) -> some View { modifier(Detto(testo: t)) } }

struct CartellinoVisto: View {
    let c: Cartellino
    var body: some View {
        Ancorato(dove: c.dove) {
            Text(c.testo).font(.inter(12)).foregroundStyle(Tema.testo).padding(9).frame(maxWidth: 358).fixedSize()
                .fondo(Tema.dettoFondo, Tema.raggioP).bordo(Tema.filo, Tema.raggioP)
        }
        .allowsHitTesting(false)
    }
}

/// Quanti non letti, in rosso.
struct Contatore: View {
    let numero: Int
    var body: some View {
        Text(numero > 99 ? "99+" : "\(numero)").font(.inter(10.5, 700)).foregroundStyle(Tema.bianco).fixedSize()
            .padding(.horizontal, 5).frame(minWidth: 18).frame(height: 18).background(Capsule().fill(Tema.rosso))
    }
}

struct Leva: View {
    let accesa: Bool
    let cambiata: (Bool) -> Void
    var body: some View {
        Tocco(fai: { cambiata(!accesa) }) { _, _ in
            Color.clear.fondo(accesa ? Tema.rosso : Color.velo(0x0f), 11).bordo(accesa ? Tema.rosso : Tema.filo, 11)
                .overlay(alignment: .leading) { Circle().fill(accesa ? Color.white : Tema.testoFioco).frame(width: 16, height: 16).offset(x: accesa ? 21 : 3) }
                .frame(width: 40, height: 22).animation(Tema.foglio, value: accesa)
        }
        .accessibilityAddTraits(.isToggle).accessibilityValue(accesa ? "acceso" : "spento")
    }
}

/// Una riga da riempire; `segreto` nasconde cio' che si scrive.
struct Campo: View {
    @Binding var testo: String
    let segnaposto: String
    var segreto = false
    var fuoco: FocusState<Int?>.Binding
    var numero = 0
    var inviato: () -> Void = {}
    var body: some View {
        ZStack(alignment: .leading) {
            if testo.isEmpty { Text(segnaposto).font(.inter(14)).foregroundStyle(Tema.testoSpento).allowsHitTesting(false) }
            Group { if segreto { SecureField("", text: $testo) } else { TextField("", text: $testo) } }
                .textFieldStyle(.plain).font(.inter(14)).foregroundStyle(Tema.testo).tint(Tema.testo).autocorrectionDisabled()
                .focused(fuoco, equals: numero).onSubmit(inviato)
        }
        .padding(.horizontal, 14).frame(height: 40)
        .contentShape(Rectangle()).onTapGesture { fuoco.wrappedValue = numero }
        .bordo(fuoco.wrappedValue == numero ? Tema.filo : Tema.filoScatola, Tema.raggio)
        .accessibilityLabel(segnaposto)
    }
}

/// Il tasto: rosso se e' quello principale, altrimenti col filo.
struct Tasto: View {
    let scritta: String
    var principale = true
    var fermo = false
    let premuto: () -> Void
    var body: some View {
        Tocco(fermo: fermo, fai: premuto) { sopra, _ in
            Text(scritta).font(.inter(13, 700)).foregroundStyle(Tema.bianco).fixedSize().padding(.horizontal, 22).frame(height: 40)
                .fondo(principale ? (sopra ? Tema.rossoSopra : Tema.rosso) : .clear, Tema.raggio)
                .bordo(principale ? .clear : sopra ? Tema.filo : Tema.filoScatola, Tema.raggio)
                .opacity(fermo ? 0.35 : 1)
        }
    }
}

/// Il tondo con la foto, o con le iniziali dove manca.
struct Tondo: View {
    let iniziali: String
    let foto: NSImage?
    var body: some View {
        ZStack {
            Circle().fill(Tema.velo14)
            if let foto { Image(nsImage: foto).resizable().interpolation(.high).scaledToFill().frame(width: 36, height: 36) }
            else { Text(iniziali).font(.inter(12.5, 700)).foregroundStyle(Tema.grigioC7) }
        }
        .frame(width: 36, height: 36).clipShape(Circle())
    }
}

/// Una riga di testo che si accorcia coi puntini.
struct Riga: View {
    let testo: String, colore: Color, misura: CGFloat
    var peso = 500
    init(_ t: String, _ c: Color, _ m: CGFloat, _ p: Int = 500) { (testo, colore, misura, peso) = (t, c, m, p) }
    var body: some View { Text(testo).font(.inter(misura, peso)).foregroundStyle(colore).lineLimit(1).truncationMode(.tail) }
}
