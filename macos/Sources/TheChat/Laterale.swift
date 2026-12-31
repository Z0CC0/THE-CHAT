// LA BARRA LATERALE: nome, ingranaggio e freccine; i due servizi; la ricerca; le chat del servizio scelto.
// Come `ui/laterale.slint`.
import SwiftUI

private struct TastoTesta: View {
    let icona: Icona, detto: String
    var attivo = false, gira = false
    let premuto: () -> Void
    var body: some View {
        Tocco(fai: premuto) { sopra, _ in
            Tratto(icona: icona, colore: sopra || attivo ? Tema.bianco : Tema.testoSpento).rotationEffect(.degrees(gira ? 180 : 0))
                .frame(width: 28, height: 24).fondo(sopra || attivo ? Tema.velo08 : .clear, Tema.raggioP)
        }
        .detto(detto).accessibilityLabel(detto)
    }
}

private struct Ingranaggio: View {
    var s = Stato.qui
    var body: some View {
        TastoTesta(icona: .impostazioni, detto: "Impostazioni", attivo: s.vista == "impostazioni") { Finestra.io.mettiVista(s.vista == "impostazioni" ? "chat" : "impostazioni") }
    }
}

private struct Servizio: View {
    let id: Int, nonLetti: Int
    var s = Stato.qui
    var body: some View {
        let attivo = s.servizio == id, ridotta = s.barraRidotta
        Tocco(fai: { Finestra.io.scegliServizio(id) }) { sopra, _ in
            let icona = Tratto(icona: id == 0 ? .whatsapp : .telegram, misura: 22, colore: attivo || sopra ? Tema.bianco : Tema.testoFioco)
            Group {
                if ridotta { VStack(spacing: 3) { icona; if nonLetti > 0 { Contatore(numero: nonLetti) } } }
                else { HStack(spacing: 9) { icona; if nonLetti > 0 { Contatore(numero: nonLetti) } } }
            }
            .frame(maxWidth: .infinity).frame(height: ridotta ? (nonLetti > 0 ? 57 : 42) : 44)
            .fondo(attivo ? Tema.velo10 : sopra ? Tema.velo04 : .clear, Tema.raggioM)
            .bordo(attivo || sopra ? Tema.filo : Tema.filoFioco, Tema.raggioM)
            .animation(Tema.foglio, value: attivo).animation(Tema.foglio, value: sopra)
        }
        .detto(NOMI[id]).accessibilityLabel(NOMI[id])
    }
}

private struct RigaChat: View {
    let voce: VoceChat, attiva: Bool, ridotta: Bool
    var body: some View {
        Tocco(fai: { Finestra.io.scegli(voce.id) }) { sopra, _ in
            Group {
                if ridotta {
                    Tondo(iniziali: voce.iniziali, foto: voce.foto).frame(maxWidth: .infinity, maxHeight: .infinity)
                        .overlay(alignment: .topTrailing) { if voce.nonLetti > 0 { Contatore(numero: voce.nonLetti).padding(.trailing, 4).padding(.top, 3) } }
                } else {
                    HStack(spacing: 10) {
                        Tondo(iniziali: voce.iniziali, foto: voce.foto)
                        VStack(spacing: 0) {
                            HStack(spacing: 6) {
                                Riga(voce.nome, Tema.testo, 13, 700).frame(maxWidth: .infinity, alignment: .leading)
                                if voce.fissata || voce.silenziata { Riga(voce.silenziata ? "muta" : "fissa", Tema.testoSpento, 10.5).fixedSize() }
                                if voce.gruppo { Tratto(icona: .avanti, misura: 13, colore: Tema.testoFioco).frame(width: 9) }
                                Text(voce.ora).font(.ore()).foregroundStyle(Tema.testoSpento).fixedSize()
                            }
                            .frame(height: 18)
                            HStack(spacing: 6) {
                                if voce.bozza { Riga("Bozza:", Tema.rossoErrore, 12).fixedSize() }
                                Riga(voce.ultimo, Tema.testoFioco, 12).frame(maxWidth: .infinity, alignment: .leading)
                                if voce.nonLetti > 0 { Contatore(numero: voce.nonLetti) }
                            }
                            .frame(height: 19)
                        }
                    }
                    .padding(.horizontal, 9).frame(maxHeight: .infinity)
                }
            }
            .frame(height: ridotta ? 50 : 56)
            .fondo(attiva ? Tema.velo10 : sopra ? Tema.velo04 : .clear, Tema.raggioM).bordo(attiva ? Tema.filo : .clear, Tema.raggioM)
        }
        .overlay { Destro { p in let s = Stato.qui; s.detto = nil; s.menuDove = p; s.menu = .chat(voce) } }
        .detto(ridotta ? voce.nome : "")
    }
}

/// Una riga che porta altrove: alle archiviate, o indietro.
private struct RigaVai: View {
    let scritta: String
    var nonLetti = 0, indietro = false
    let ridotta: Bool, premuto: () -> Void
    var body: some View {
        Tocco(fai: premuto) { sopra, _ in
            let colore = sopra ? Tema.bianco : Tema.testoFioco
            let icona = Tratto(icona: indietro ? .indietro : .archivio, misura: 18, colore: colore)
            Group {
                if ridotta { icona.frame(maxWidth: .infinity) } else {
                    HStack(spacing: 6) {
                        icona.padding(.leading, indietro ? 19 : 18).frame(width: 49, alignment: .leading)
                        Riga(scritta, indietro ? Tema.testo : colore, 13, 700).frame(maxWidth: .infinity, alignment: .leading)
                        if nonLetti > 0 { Text("\(nonLetti)").font(.ore()).foregroundStyle(Tema.testoFioco) }
                    }
                    .padding(.trailing, 9)
                }
            }
            .frame(height: 40).fondo(sopra ? Tema.velo04 : .clear, Tema.raggioM)
        }
        .detto(ridotta ? scritta : "")
    }
}

private struct Ricerca: View {
    @Bindable var s = Stato.qui
    @FocusState private var fuoco: Bool
    var body: some View {
        ZStack(alignment: .leading) {
            if s.cercato.isEmpty { Text("Cerca").font(.inter(12.5)).foregroundStyle(Tema.testoSpento).allowsHitTesting(false) }
            TextField("", text: $s.cercato).textFieldStyle(.plain).font(.inter(12.5)).foregroundStyle(Tema.testo).tint(Tema.testo).autocorrectionDisabled()
                .focused($fuoco).onExitCommand { s.cercato = "" }.accessibilityLabel("Cerca")
        }
        .padding(.horizontal, 11).frame(height: 34).contentShape(Rectangle()).onTapGesture { fuoco = true }
        .bordo(fuoco ? Tema.filo : Tema.filoPillola, Tema.raggio)
        .onChange(of: s.cercato) { Finestra.io.disegna() }
    }
}

struct Laterale: View {
    var s = Stato.qui
    var body: some View {
        let ridotta = s.barraRidotta
        VStack(spacing: 0) {
            // IN TESTA: il nome, l'ingranaggio e la freccina
            if ridotta {
                VStack(spacing: 6) {
                    Image(nsImage: Icona.nuvolette(24)).frame(width: 24, height: 24)
                    Ingranaggio()
                    TastoTesta(icona: .freccine, detto: "Allarga la barra", gira: true) { Finestra.io.riduci(false) }
                }
                .frame(height: 83, alignment: .top)
            } else {
                HStack(spacing: 4) {
                    HStack(spacing: 0) {
                        Text("THE ").foregroundStyle(Tema.bianco)
                        Text("CHAT").foregroundStyle(Tema.rosso)
                    }
                    .font(.inter(24, 800)).tracking(-0.48).fixedSize().frame(maxWidth: .infinity, alignment: .leading)
                    Ingranaggio()
                    TastoTesta(icona: .freccine, detto: "Riduci la barra") { Finestra.io.riduci(true) }
                }
                .padding(.horizontal, 2).padding(.top, 2).frame(height: 30)
            }
            // I DUE SERVIZI
            let due = Group { Servizio(id: 0, nonLetti: s.nonLettiWhatsApp); Servizio(id: 1, nonLetti: s.nonLettiTelegram) }
            Group { if ridotta { VStack(spacing: 8) { due } } else { HStack(spacing: 8) { due } } }.padding(.vertical, 10)
            // LA RICERCA
            if !ridotta { Ricerca().padding(.bottom, 8) }
            // DOVE SI E': le archiviate o un gruppo, con la via per tornare
            if !s.luogo.isEmpty { RigaVai(scritta: s.luogo, indietro: true, ridotta: ridotta) { Finestra.io.indietro() } }
            // LE CHAT
            ScrollView(.vertical) {
                LazyVStack(spacing: 3) {
                    if s.archiviate > 0 { RigaVai(scritta: "Archiviate", nonLetti: s.archiviateNonLetti, ridotta: ridotta) { Finestra.io.apriArchivio() } }
                    ForEach(s.chat) { v in RigaChat(voce: v, attiva: s.aperta == v.id || (v.gruppo && s.apertaGruppo == v.id), ridotta: ridotta) }
                    if s.chat.isEmpty {
                        Text(ridotta ? "—" : !s.passo.isEmpty ? "\(NOMI[s.servizio]) non è collegato" : s.elencoVuoto)
                            .font(.inter(12)).foregroundStyle(Tema.testoSpento).multilineTextAlignment(.center).frame(maxWidth: .infinity, minHeight: 40)
                    }
                }
            }
            .scrollIndicators(.never).frame(maxHeight: .infinity)
            // IN FONDO: la versione
            Rectangle().fill(Tema.filoFioco).frame(height: 1).padding(.top, 10).padding(.bottom, 12)
            Text(s.senzaRete ? (ridotta ? "off" : "\(NOMI[s.servizio]): senza rete") : "v\(s.versione)").font(.ore())
                .foregroundStyle(s.senzaRete ? Tema.rossoErrore : Tema.testoSpento).lineLimit(1).frame(maxWidth: .infinity, alignment: ridotta ? .center : .leading)
        }
        .padding(.vertical, 13).padding(.horizontal, ridotta ? 9 : 13)
        .frame(width: ridotta ? 86 : 266).tagliata(Tema.raggioG).bordo(Tema.filo, Tema.raggioG)
        .animation(Tema.foglio, value: ridotta)
    }
}
