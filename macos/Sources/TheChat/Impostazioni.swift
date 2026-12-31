// LE IMPOSTAZIONI: gli interruttori, i file, l'account. Come `ui/impostazioni.slint`.
import SwiftUI

private struct Voce: View {
    let nome: String, scritta: String, detto: String
    var s = Stato.qui
    var body: some View {
        HStack(spacing: 16) {
            VStack(alignment: .leading, spacing: 2) {
                Text(scritta).font(.inter(14, 700)).foregroundStyle(Tema.testo)
                Text(detto).font(.inter(12)).foregroundStyle(Tema.testoFioco).fixedSize(horizontal: false, vertical: true)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            Leva(accesa: s.leva(nome)) { Finestra.io.interruttore(nome, $0) }.accessibilityLabel(scritta)
        }
    }
}
private struct Titolo: View { let t: String; init(_ t: String) { self.t = t }; var body: some View { Text(t).font(.inter(11, 700)).tracking(0.6).foregroundStyle(Tema.testoSpento) } }
private struct Filo: View { var body: some View { Rectangle().fill(Tema.filoFioco).frame(height: 1) } }

/// Cio' che non si disfa si preme due volte.
private struct DueVolte: View {
    let detto: String, avverte: String, tasto: String, davvero: String, fai: () -> Void
    @State private var sicuro = false
    var body: some View {
        HStack(spacing: 16) {
            Text(sicuro ? avverte : detto).font(.inter(13)).foregroundStyle(Tema.testoFioco).fixedSize(horizontal: false, vertical: true).frame(maxWidth: .infinity, alignment: .leading)
            Tasto(scritta: sicuro ? davvero : tasto, principale: sicuro) { if sicuro { sicuro = false; fai() } else { sicuro = true } }
        }
    }
}

struct Impostazioni: View {
    var s = Stato.qui
    private var io: Finestra { .io }
    var body: some View {
        let dentro = s.telegramDentro || s.whatsappDentro
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: 16) {
                Text("IMPOSTAZIONI").font(.inter(20, 800)).foregroundStyle(Tema.testo)
                Titolo("AVVISI")
                Voce(nome: "avvisi", scritta: "Avvisi di macOS", detto: "Un avviso per ogni messaggio nuovo, tranne le chat silenziate e i canali.")
                Voce(nome: "suono", scritta: "Suono", detto: "Gli avvisi suonano.")
                Voce(nome: "resta_acceso", scritta: "Resta collegato a finestra chiusa", detto: "Gli avvisi continuano ad arrivare. Spento, chiudendo la finestra si spegne tutto.")
                Filo()
                Titolo("FILE SUL MAC")
                Voce(nome: "scarica_foto", scritta: "Scarica le foto da sole", detto: "Spento, vedi un'anteprima sfocata e la foto si scarica solo quando la premi. Video, GIF e documenti aspettano sempre il clic.")
                Voce(nome: "tieni_file", scritta: "Tieni foto e video sul Mac", detto: "Spento, foto, video, GIF e vocali si eliminano dal Mac quando lasci la chat: per rivederli si riscaricano. I documenti restano.")
                if dentro {
                    DueVolte(detto: s.spazio, avverte: "Elimina dal Mac foto, video e documenti scaricati, comprese le modifiche che hai fatto ai documenti. Su Telegram restano; WhatsApp li tiene per poco, poi serve il telefono acceso. Premi ancora per eliminare.",
                             tasto: "ELIMINA TUTTI", davvero: "ELIMINA DAVVERO") { io.svuota() }
                }
                Filo()
                Titolo("COSA PUÒ FARE L'AI DAL TERMINALE")
                Voce(nome: "ai_telegram", scritta: "Leggere Telegram", detto: "Ciò che l'AI legge esce dal Mac, comprese le parole degli altri. I termini di Telegram possono vietarlo: rischi l'accesso all'API.")
                Voce(nome: "ai_whatsapp", scritta: "Leggere WhatsApp", detto: "Ciò che l'AI legge esce dal Mac, comprese le parole degli altri.")
                Voce(nome: "ai_invia", scritta: "Inviare da sola", detto: "Spento, l'AI prepara solo bozze e INVIA lo premi tu. Acceso, può inviare, modificare, reagire ed eliminare.")
                if dentro { Filo(); Titolo("ACCOUNT") }
                if s.telegramDentro {
                    DueVolte(detto: "Telegram è collegato su questo Mac.", avverte: "Per rientrare servirà di nuovo il codice. Premi ancora per uscire.", tasto: "ESCI DA TELEGRAM", davvero: "ESCI DAVVERO") { io.entra("esci", "telegram") }
                }
                if s.whatsappDentro {
                    DueVolte(detto: "WhatsApp è collegato su questo Mac. Il telefono va acceso almeno una volta ogni 14 giorni.",
                             avverte: "Le chat di WhatsApp spariscono da questo Mac, non dal telefono; per rientrare servirà un altro codice QR. Premi ancora per uscire.", tasto: "ESCI DA WHATSAPP", davvero: "ESCI DAVVERO") { io.entra("esci", "whatsapp") }
                }
                Text("App non ufficiale. Telegram passa dalla sua API, con TDLib; WhatsApp da whatsmeow, che WhatsApp non autorizza.").font(.inter(12)).foregroundStyle(Tema.testoSpento)
            }
            .padding(24).frame(maxWidth: 720, alignment: .leading).frame(maxWidth: .infinity, alignment: .leading)
        }
        .scrollIndicators(.never)
        .onAppear { io.contaSpazio() }
    }
}
