// IL MENU DEL TASTO DESTRO, disegnato da noi come su Windows: quello di sistema non segue l'aspetto dell'app.
// E la scelta di a chi inoltrare. Come `ui/menu.slint`.
import SwiftUI

private struct Voce: View {
    let scritta: String
    var rossa = false, avanti = false, indietro = false
    let premuta: () -> Void
    var body: some View {
        Tocco(fai: premuta) { sopra, giu in
            HStack(spacing: 0) {
                if indietro { Tratto(icona: .indietro, colore: Tema.testoFioco).padding(.leading, 5).padding(.trailing, 5) } else { Color.clear.frame(width: 11) }
                Riga(scritta, rossa ? Tema.rossoErrore : Tema.testo, 13).frame(maxWidth: .infinity, alignment: .leading)
                if avanti { Tratto(icona: .avanti, misura: 15, colore: Tema.testoFioco).padding(.trailing, 8) } else { Color.clear.frame(width: 11) }
            }
            .frame(height: 32).fondo(giu ? Tema.velo14 : sopra ? Tema.velo10 : .clear, Tema.raggio)
        }
        .accessibilityLabel(scritta)
    }
}

private struct Filo: View { var body: some View { Rectangle().fill(Tema.filoFioco).frame(height: 1).padding(.horizontal, 11).frame(height: 9) } }

struct MenuDestro: View {
    let menu: MenuAperto, dove: CGPoint
    @State private var pagina = ""      // elimina | sicuro | ""
    private var s: Stato { .qui }
    private var io: Finestra { .io }

    var body: some View {
        ZStack {
            Coperta { s.menu = nil }
            Ancorato(dove: dove) {
                VStack(spacing: 0) {
                    switch menu {
                    case .messaggio(let m): messaggio(m)
                    case .chat(let c): chat(c)
                    }
                }
                .padding(5).frame(width: 236).background { Coperta(rotella: false) {} }.fondo(Tema.menuFondo, Tema.raggioM).bordo(Tema.filoScatola, Tema.raggioM)
                .shadow(color: .black.opacity(0.75), radius: 9)
            }
        }
    }

    @ViewBuilder private func messaggio(_ m: Messaggio) -> some View {
        let fai = { (cosa: String) in s.menu = nil; io.suMessaggio(Int64(m.id) ?? 0, cosa) }
        if pagina.isEmpty {
            HStack(spacing: 0) {
                ForEach(["👍", "❤", "😁", "😢", "🔥", "👏"], id: \.self) { e in
                    Tocco(fai: { fai("reagisci " + e) }) { sopra, _ in
                        Text(e == "❤" ? "❤\u{fe0f}" : e).font(.system(size: 17)).frame(maxWidth: .infinity, maxHeight: .infinity).fondo(sopra ? Tema.velo14 : .clear, Tema.raggio)
                    }
                }
            }
            .padding(.horizontal, 3).frame(height: 38)
            if m.miaReazione { Voce(scritta: "Togli la reazione") { fai("togli-reazione") } }
            Filo()
            Voce(scritta: "Rispondi") { fai("rispondi") }
            if m.inoltrabile { Voce(scritta: "Inoltra…") { s.menu = nil; io.inoltraCerca(""); s.inoltra = m.id } }
            if m.mio && m.diTesto { Voce(scritta: "Modifica") { fai("modifica") } }
            Voce(scritta: m.fissato ? "Non fissare più" : "Fissa") { fai(m.fissato ? "non-fissare" : "fissa") }
            if !m.testo.isEmpty { Voce(scritta: "Copia") { Sistema.copia(s.menuScelto.isEmpty ? m.testo : s.menuScelto); s.menu = nil } }
            if !m.file.isEmpty {
                Filo()
                Voce(scritta: "Salva con nome…") { fai("salva") }
                Voce(scritta: "Mostra nella cartella") { fai("cartella") }
                Voce(scritta: "Apri con macOS") { fai("apri-fuori") }
            }
            Filo()
            Voce(scritta: "Elimina", rossa: true, avanti: true) { pagina = "elimina" }
        } else {
            Voce(scritta: "Elimina", indietro: true) { pagina = "" }
            Filo()
            Voce(scritta: "Solo per me", rossa: true) { fai("elimina") }
            if m.perTutti { Voce(scritta: "Per tutti", rossa: true) { fai("elimina-per-tutti") } }
        }
    }

    @ViewBuilder private func chat(_ c: VoceChat) -> some View {
        let fai = { (cosa: String, v: Bool) in s.menu = nil; io.suChat(c.id, cosa, v) }
        if c.argomento { Voce(scritta: "Segna come letto") { fai("segna", true) } }
        else if pagina.isEmpty {
            Voce(scritta: c.archiviata ? "Togli dalle archiviate" : "Archivia") { fai("archivia", !c.archiviata) }
            Voce(scritta: c.fissata ? "Togli dalla cima" : "Fissa in cima") { fai("fissa", !c.fissata) }
            Voce(scritta: c.silenziata ? "Attiva le notifiche" : "Silenzia") { fai("silenzia", !c.silenziata) }
            Voce(scritta: c.nonLetti > 0 ? "Segna come letta" : "Segna da leggere") { fai("segna", c.nonLetti > 0) }
            Filo()
            Voce(scritta: c.siLascia ? (c.canale ? "Esci dal canale" : "Esci dal gruppo") : "Elimina la chat", rossa: true, avanti: true) { pagina = "sicuro" }
        } else {
            // non si torna indietro: si chiede due volte
            Voce(scritta: "Annulla", indietro: true) { pagina = "" }
            Text(c.siLascia ? "Gli altri vedono l'uscita. Per rientrare può servire un invito." : "I messaggi spariscono per te, anche dal telefono. All'altra persona restano.")
                .font(.inter(12)).foregroundStyle(Tema.testoFioco).fixedSize(horizontal: false, vertical: true).frame(maxWidth: .infinity, alignment: .leading)
                .padding(.horizontal, 11).padding(.top, 3).padding(.bottom, 11)
            Voce(scritta: (c.siLascia ? "Esci da «" : "Elimina «") + c.nome + "»", rossa: true) { fai(c.siLascia ? "esci" : "elimina", true) }
        }
    }
}

struct Inoltra: View {
    var s = Stato.qui
    @State private var cerca = ""
    @FocusState private var fuoco: Int?
    var body: some View {
        GeometryReader { g in
            ZStack {
                Tema.sopraFoto
                Coperta(rotella: false) { s.inoltra = "" }
                VStack(alignment: .leading, spacing: 12) {
                    Text("INOLTRA A").font(.inter(15, 800)).foregroundStyle(Tema.testo)
                    Campo(testo: $cerca, segnaposto: "Cerca", fuoco: $fuoco).onChange(of: cerca) { Finestra.io.inoltraCerca(cerca) }
                    ScrollView(.vertical) {
                        LazyVStack(spacing: 0) {
                            ForEach(s.inoltraChat) { v in
                                Tocco(fai: { Finestra.io.inoltraA(v.id) }) { sopra, _ in
                                    HStack(spacing: 12) { Tondo(iniziali: v.iniziali, foto: v.foto); Riga(v.nome, Tema.testo, 13, 700).frame(maxWidth: .infinity, alignment: .leading) }
                                        .padding(.leading, 8).padding(.trailing, 10).frame(height: 50).fondo(sopra ? Tema.velo10 : .clear, Tema.raggioM)
                                }
                            }
                            if s.inoltraChat.isEmpty { Text("Nessuna chat").font(.inter(13)).foregroundStyle(Tema.testoSpento).frame(maxWidth: .infinity) }
                        }
                    }
                    .scrollIndicators(.never)
                }
                .padding(16).frame(width: 380, height: min(520, g.size.height - 80)).background { Coperta(rotella: false) {} }
                .fondo(Tema.menuFondo, Tema.raggioG).bordo(Tema.filoScatola, Tema.raggioG)
            }
        }
        .onAppear { fuoco = 0 }
    }
}
