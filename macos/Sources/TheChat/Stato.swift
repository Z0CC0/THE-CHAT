// CIO' CHE LA FINESTRA MOSTRA, come `ui/stato.slint`. I dati li mette `Finestra`, sempre dal filo dell'interfaccia.
import AppKit
import Observation

struct VoceChat: Equatable, Identifiable {
    var id = ""
    var nome = ""
    var iniziali = ""
    var ultimo = ""
    var bozza = false          // `ultimo` e' una bozza non inviata
    var ora = ""
    var nonLetti = 0
    var fissata = false
    var silenziata = false
    var gruppo = false         // diviso in argomenti: si apre nella barra
    var argomento = false      // e' uno di quegli argomenti
    var siLascia = false       // un gruppo o un canale di cui si fa parte: si esce, non si elimina
    var canale = false
    var archiviata = false
    var foto: NSImage?
}

struct Messaggio: Equatable, Identifiable {
    var id = ""
    var giorno = ""            // sopra il primo messaggio di ogni giorno
    var mio = false
    var autore = ""            // solo nei gruppi
    var risposta = ""          // il messaggio a cui risponde, in breve
    var testo = ""
    var diTesto = false        // si puo' modificare
    var file = ""              // il nome del file, se c'e'
    var estensione = ""        // PDF, ZIP…
    var sottoFile = ""         // quanto pesa, e cosa fa il clic
    var siVede = false         // foto, video o gif: ha un riquadro suo
    var rapporto: CGFloat = 0.625   // altezza / larghezza di quel riquadro
    var segno = ""             // GIF, ▶, o a che punto e' lo scaricamento
    var foto: NSImage?
    var ora = ""               // con «modificato», se lo e'
    var stato = 0              // 0 ricevuto, 1 in invio, 2 inviato, 3 letto, 4 fallito
    var reazioni = ""
    var miaReazione = false
    var fissato = false
    var perTutti = false       // si puo' provare a eliminarlo anche per gli altri
    var inoltrabile = false
}

enum MenuAperto: Equatable { case messaggio(Messaggio), chat(VoceChat) }
struct Cartellino: Equatable { var testo: String; var dove: CGPoint }

@Observable final class Stato {
    static let qui = Stato()

    let versione = Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "?"
    // il menu del tasto destro: su cosa, e dove
    var menu: MenuAperto?
    var menuDove = CGPoint.zero
    var menuScelto = ""   // il pezzo di testo che «Copia» prende al posto di tutto il messaggio
    var detto: Cartellino?
    // «Inoltra»: quale messaggio ("" = chiuso), a chi
    var inoltra = ""
    var inoltraChat: [VoceChat] = []
    var vista = "chat"                 // chat | impostazioni
    var barraRidotta = false
    var servizio = 1                   // 0 WhatsApp, 1 Telegram
    var nonLettiWhatsApp = 0
    var nonLettiTelegram = 0
    var chat: [VoceChat] = []
    var luogo = ""                     // il nome di cio' che la barra elenca, se non sono le chat
    var archiviate = 0                 // quante, se la riga va mostrata
    var archiviateNonLetti = 0
    var elencoVuoto = ""
    var aperta = ""                    // l'id della chat aperta; con un argomento, «chat:argomento»
    var apertaGruppo = ""
    var apertaNome = ""
    var apertaIniziali = ""
    var apertaSotto = ""
    var apertaFoto: NSImage?
    var messaggi: [Messaggio] = []
    var altriVecchi = false
    var cercato = ""
    var bozza = ""
    // sopra la casella: cosa si sta facendo («Rispondi a…», «Modifica», un file)
    var sopraCasella = ""
    var sopraFoto: NSImage?
    // la gif che gira: il suo messaggio, e il file
    var gira = ""
    var giraFile: URL?
    // la foto grande, o il video
    var visore = false
    var visorePronto = false
    var visoreFoto: NSImage?
    var visoreDetto = ""
    var visoreAttesa = ""
    var visoreVideo = false
    var visoreCorre = false
    var visoreMuto = false
    var visorePunto = 0.0              // da 0 a 1
    var visoreTempo = ""
    var spazio = ""                    // quanto occupano i file
    var avviso = ""                    // un errore, in basso, per qualche secondo
    // l'accesso
    var passo = "attesa"               // api | telefono | codice | password | qr | attesa | "" (collegato): del servizio scelto
    var passoDetto = "Un momento…"
    var passoErrore = ""
    var passoLavora = false
    var senzaRete = false
    var qr: NSImage?
    var whatsappDentro = false
    var telegramDentro = false
    // gli interruttori
    var leve: [String: Bool] = ["avvisi": false, "suono": false, "resta_acceso": false, "scarica_foto": true, "tieni_file": true, "ai_telegram": false, "ai_whatsapp": false, "ai_invia": false]
    var giu = 0                        // cresce quando i messaggi devono tornare in fondo
    var fuoco = 0                      // cresce quando si deve tornare a scrivere nella casella

    func leva(_ nome: String) -> Bool { leve[nome] ?? false }
}
