// LA FOTO GRANDE, o il video, al posto della chat. Esc o un clic fuori chiudono, le frecce cambiano, lo spazio ferma il video
// (i tasti li ascolta `main.swift`).
import SwiftUI

private struct TastoVisore: View {
    let icona: Icona, misura: CGFloat, detto: String, premuto: () -> Void
    var body: some View {
        Tocco(fai: premuto) { sopra, _ in
            Tratto(icona: icona, misura: misura, colore: sopra ? Tema.bianco : Tema.testoFioco).frame(width: 36, height: 36).fondo(sopra ? Tema.velo14 : .clear, Tema.raggio)
        }
        .detto(detto).accessibilityLabel(detto)
    }
}

struct Visore: View {
    var s = Stato.qui
    private var io: Finestra { .io }

    var body: some View {
        ZStack {
            Tema.nero.contentShape(Rectangle()).onTapGesture { io.chiudiVisore() }
            immagine.padding(.horizontal, 64).padding(.top, 62).padding(.bottom, s.visoreVideo ? 60 : 24)
            if !s.visorePronto {
                Text(s.visoreAttesa).font(.inter(14, 700)).foregroundStyle(Tema.bianco).fixedSize().padding(.horizontal, 14).frame(height: 34).background(Capsule().fill(Tema.sopraFoto)).allowsHitTesting(false)
            }
        }
        .overlay(alignment: .bottom) { if s.visoreVideo { barra.padding(.horizontal, 64).frame(height: 44).padding(.bottom, 8) } }
        .overlay(alignment: .top) { testa }
        .overlay(alignment: .leading) { TastoVisore(icona: .indietro, misura: 22, detto: "Prima") { io.altraFoto(-1) }.padding(.leading, 14) }
        .overlay(alignment: .trailing) { TastoVisore(icona: .avanti, misura: 22, detto: "Dopo") { io.altraFoto(1) }.padding(.trailing, 14) }
    }

    @ViewBuilder private var immagine: some View {
        if s.visoreVideo && s.visorePronto {
            Schermo(cosa: .video).contentShape(Rectangle()).onTapGesture { io.visorePausa() }.pointerStyle(.link)
        } else if let f = s.visoreFoto {
            // una foto piccola resta piccola
            GeometryReader { g in
                let piccola = s.visorePronto && f.size.width < g.size.width && f.size.height < g.size.height
                Image(nsImage: f).resizable().interpolation(.high).scaledToFit()
                    .frame(width: piccola ? f.size.width : g.size.width, height: piccola ? f.size.height : g.size.height).frame(width: g.size.width, height: g.size.height)
            }
            .opacity(s.visorePronto ? 1 : 0.5).allowsHitTesting(false)
        }
    }

    private var testa: some View {
        HStack(spacing: 8) {
            Riga(s.visoreDetto, Tema.testoFioco, 13).frame(maxWidth: .infinity, alignment: .leading)
            ForEach([("Apri fuori", "apri-fuori"), ("Salva…", "salva")], id: \.1) { v in
                Tocco(fai: { io.suVisore(v.1) }) { sopra, _ in
                    Text(v.0).font(.inter(12.5, 700)).foregroundStyle(Tema.testo).fixedSize().padding(.horizontal, 12).frame(height: 32).bordo(sopra ? Tema.filo : Tema.filoPillola, Tema.raggio)
                }
            }
            TastoVisore(icona: .chiudi, misura: 18, detto: "Chiudi") { io.chiudiVisore() }
        }
        .padding(.leading, 20).padding(.trailing, 13).frame(height: 62)
    }

    private var barra: some View {
        HStack(spacing: 10) {
            TastoVisore(icona: s.visoreCorre ? .pausa : .corri, misura: 20, detto: s.visoreCorre ? "Pausa" : "Riprendi") { io.visorePausa() }
            GeometryReader { g in
                let p = min(max(s.visorePunto, 0), 1)
                ZStack(alignment: .leading) {
                    Capsule().fill(Tema.velo14).frame(height: 4)
                    Capsule().fill(Tema.rosso).frame(width: g.size.width * p, height: 4)
                    Circle().fill(Tema.bianco).frame(width: 12, height: 12).offset(x: (g.size.width - 12) * p)
                }
                .frame(maxHeight: .infinity).contentShape(Rectangle()).pointerStyle(.link)
                .gesture(DragGesture(minimumDistance: 0).onChanged { io.visoreSalta($0.location.x / max(1, g.size.width)) })
            }
            Text(s.visoreTempo).font(.ore(11, .medium)).foregroundStyle(Tema.testoFioco).fixedSize().frame(minWidth: 84, alignment: .trailing)
            TastoVisore(icona: s.visoreMuto ? .muto : .suono, misura: 20, detto: s.visoreMuto ? "Riaccendi il suono" : "Togli il suono") { io.visoreSuono() }
        }
    }
}
