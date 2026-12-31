// LA CHAT APERTA: chi e', i messaggi, la casella per scrivere. Come `ui/conversazione.slint`.
import SwiftUI

private struct Filo: View { var body: some View { Rectangle().fill(Tema.filoPillola).frame(height: 1) } }

struct Conversazione: View {
    var s = Stato.qui
    @State private var alto: CGFloat = 40
    @State private var fuoco = false

    var body: some View {
        VStack(spacing: 0) {
            // IN TESTA
            HStack(spacing: 12) {
                Tondo(iniziali: s.apertaIniziali, foto: s.apertaFoto)
                VStack(alignment: .leading, spacing: 2) {
                    Riga(s.apertaNome, Tema.testo, 15, 700)
                    // vuoto occupa lo stesso la sua riga
                    Riga(s.apertaSotto.isEmpty ? " " : s.apertaSotto, Tema.testoFioco, 12)
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.horizontal, 20).frame(height: 62).overlay(alignment: .bottom) { Filo() }
            Messaggi().frame(maxWidth: .infinity, maxHeight: .infinity).clipped()
            // COSA SI STA FACENDO: rispondere, modificare, allegare
            if !s.sopraCasella.isEmpty {
                HStack(spacing: 12) {
                    if let f = s.sopraFoto { Image(nsImage: f).resizable().interpolation(.high).scaledToFill().frame(width: 60, height: 60).tagliata(Tema.raggio) }
                    Riga(s.sopraCasella, Tema.testoFioco, 12.5).frame(maxWidth: .infinity, alignment: .leading)
                    Tocco(fai: { Finestra.io.mettiSopra(.niente) }) { sopra, _ in Riga("Annulla", sopra ? Tema.bianco : Tema.testoSpento, 12.5, 700).fixedSize().frame(maxHeight: .infinity) }
                }
                .padding(.horizontal, 20).frame(height: s.sopraFoto != nil ? 84 : 36).overlay(alignment: .top) { Filo() }
            }
            // LA CASELLA
            HStack(alignment: .bottom, spacing: 10) {
                Tocco(fai: { Finestra.io.allega() }) { sopra, _ in
                    Tratto(icona: .piu, misura: 18, colore: sopra ? Tema.bianco : Tema.testoFioco).frame(width: 40, height: 40).bordo(Tema.filoPillola, Tema.raggio)
                }
                .detto("Allega una foto o un file").accessibilityLabel("Allega una foto o un file")
                Casella(alto: $alto, fuoco: $fuoco).frame(height: alto - 22).padding(.horizontal, 14).padding(.vertical, 11)
                    .overlay(alignment: .leading) { if s.bozza.isEmpty { Text("Scrivi un messaggio…").font(.inter(14)).foregroundStyle(Tema.testoSpento).padding(.leading, 14).allowsHitTesting(false) } }
                    .contentShape(Rectangle()).onTapGesture { s.fuoco += 1 }.pointerStyle(.horizontalText)
                    .bordo(fuoco ? Tema.filo : Tema.filoScatola, Tema.raggio)
                Tocco(fai: { Finestra.io.invia(); s.fuoco += 1 }) { sopra, _ in
                    Text("INVIA").font(.inter(13, 700)).foregroundStyle(Tema.bianco).frame(width: 81, height: 40).fondo(sopra ? Tema.rossoSopra : Tema.rosso, Tema.raggio)
                }
            }
            .padding(.horizontal, 20).padding(.vertical, 14).overlay(alignment: .top) { Filo() }
        }
    }
}
