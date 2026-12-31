// LA FINESTRA: barra laterale a sinistra, il riquadro a destra, gli strati in cima. Come `ui/principale.slint`.
import AppKit
import SwiftUI

/// La fascia in alto: ci si trascina la finestra, due clic la ingrandiscono come vuole il sistema.
private struct Fascia: NSViewRepresentable {
    final class Vista: NSView {
        override var mouseDownCanMoveWindow: Bool { true }
        override func mouseDown(with e: NSEvent) {
            guard e.clickCount == 2 else { window?.performDrag(with: e); return }
            if UserDefaults.standard.string(forKey: "AppleActionOnDoubleClick") == "Minimize" { window?.performMiniaturize(nil) } else { window?.performZoom(nil) }
        }
    }
    func makeNSView(context: Context) -> Vista { Vista() }
    func updateNSView(_ v: Vista, context: Context) {}
}

struct Radice: View {
    var s = Stato.qui
    var body: some View {
        ZStack {
            Tema.nero
            VStack(spacing: 0) {
                Fascia().frame(height: 32)
                HStack(spacing: 14) { Laterale(); riquadro }.padding(.init(top: 2, leading: 16, bottom: 16, trailing: 16))
            }
            .allowsHitTesting(s.menu == nil && s.inoltra.isEmpty)
            if !s.inoltra.isEmpty { Inoltra() }
            if let m = s.menu { MenuDestro(menu: m, dove: s.menuDove) }
            if let c = s.detto { CartellinoVisto(c: c) }
        }
        .ignoresSafeArea().font(.inter(14)).environment(\.colorScheme, .dark)
    }

    private var riquadro: some View {
        ZStack {
            if s.vista == "impostazioni" { Impostazioni() }
            else if !s.aperta.isEmpty { Conversazione().allowsHitTesting(!s.visore); if s.visore { Visore() } }
            else if !s.passo.isEmpty { Accesso() }
            else { Text("Scegli una chat").font(.inter(14)).foregroundStyle(Tema.testoSpento) }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay(alignment: .bottom) {
            if !s.avviso.isEmpty {
                Text(s.avviso).font(.inter(13)).foregroundStyle(Tema.testo).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
                    .padding(.horizontal, 16).padding(.vertical, 10).fondo(Tema.dettoFondo, Tema.raggio).bordo(Tema.rossoErrore, Tema.raggio).padding(.horizontal, 20).padding(.bottom, 90)
            }
        }
        .tagliata(Tema.raggioG - 1).padding(1).bordo(Tema.filo, Tema.raggioG)
    }
}
