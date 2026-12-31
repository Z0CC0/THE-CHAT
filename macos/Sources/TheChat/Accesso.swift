// L'ACCESSO al servizio scelto, un passo alla volta. Cio' che si scrive va a Telegram e non si conserva qui; a WhatsApp si
// entra inquadrando un codice col telefono. Come `ui/accesso.slint`.
import SwiftUI

struct Accesso: View {
    var s = Stato.qui
    @State private var uno = ""
    @State private var due = ""
    @FocusState private var fuoco: Int?

    private func manda() { if !s.passoLavora && !uno.isEmpty { Finestra.io.entra(s.passo, uno, due) } }

    var body: some View {
        let scrive = s.passo != "attesa" && s.passo != "qr"
        GeometryReader { g in
            VStack(spacing: 12) {
                Text((s.passo == "attesa" ? "" : "COLLEGA ") + NOMI[s.servizio].uppercased()).font(.inter(20, 800)).foregroundStyle(Tema.testo)
                Text(s.passoDetto).font(.inter(13)).foregroundStyle(Tema.testoFioco).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true)
                if s.passo == "api" { Tasto(scritta: "APRI MY.TELEGRAM.ORG", principale: false) { Sistema.apriSito("https://my.telegram.org/apps") } }
                if scrive {
                    Campo(testo: $uno, segnaposto: ["api": "api_id", "telefono": "+39 333 1234567", "codice": "Codice"][s.passo] ?? "Password", segreto: s.passo == "password", fuoco: $fuoco, numero: 1) { if s.passo == "api" { fuoco = 2 } else { manda() } }
                }
                if s.passo == "api" { Campo(testo: $due, segnaposto: "api_hash", segreto: true, fuoco: $fuoco, numero: 2, inviato: manda) }
                if !s.passoErrore.isEmpty { Text(s.passoErrore).font(.inter(13)).foregroundStyle(Tema.rossoErrore).multilineTextAlignment(.center).fixedSize(horizontal: false, vertical: true) }
                if s.passo == "qr" {
                    if let q = s.qr { Image(nsImage: q).resizable().interpolation(.none).frame(width: 300, height: 300).background(.white).tagliata(Tema.raggio).accessibilityLabel("Codice QR") }
                    else { Tasto(scritta: s.passoLavora ? "UN MOMENTO…" : "MOSTRA IL CODICE QR", fermo: s.passoLavora) { Finestra.io.entra("qr") } }
                }
                if scrive { Tasto(scritta: s.passoLavora ? "UN MOMENTO…" : "AVANTI", fermo: s.passoLavora, premuto: manda) }
            }
            .frame(width: min(420, g.size.width - 48)).frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .onChange(of: s.passo, initial: true) {
            (uno, due) = ("", "")
            fuoco = nil   // quello della password e' un campo diverso: il cursore va ridato quando c'e'
            if scrive { DispatchQueue.main.async { fuoco = 1 } }
        }
        .task(id: s.passo) {
            // a Mac carico il campo puo' nascere dopo, e il cursore si perde: per tre secondi, se manca davvero, si ridà
            var senza = 0, dove = 1
            for _ in 0..<60 where scrive {
                try? await Task.sleep(for: .milliseconds(50))
                if Task.isCancelled { return }
                senza = delegato.finestra?.firstResponder is NSTextView ? 0 : senza + 1
                if senza == 3 { dove = fuoco ?? 1; fuoco = nil }
                if senza == 4 { fuoco = dove; senza = 0 }
            }
        }
    }
}
