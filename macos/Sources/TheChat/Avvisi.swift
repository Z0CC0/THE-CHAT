// GLI AVVISI: li decide il motore (`/attendi`, campo `avvisi`), li mostra il Centro Notifiche. Il clic apre quella chat.
import AppKit
import UserNotifications

final class Avvisi: NSObject, UNUserNotificationCenterDelegate {
    static let qui = Avvisi()
    /// Senza pacchetto (appena compilato, o in una prova) il centro notifiche non c'e', e chiederlo fa cadere il programma.
    private let centro: UNUserNotificationCenter? = Bundle.main.bundleURL.pathExtension == "app" && !Prove.inProva ? .current() : nil

    func parti() { centro?.delegate = self }

    /// Il permesso si chiede al primo avviso, quando si capisce a cosa serve.
    func mostra(_ a: O) {
        if Prove.annota("avviso", "\(a.t("titolo")) | \(a.t("testo"))") { return }
        guard let centro else { return }
        let c = UNMutableNotificationContent()
        c.title = a.t("titolo")
        c.body = a.t("testo")
        c.sound = a.b("suono") ? .default : nil
        c.userInfo = ["chat": NSNumber(value: a.n("chat")), "argomento": NSNumber(value: a.n("argomento"))]
        // uno per chat: quello nuovo prende il posto di quello di prima
        let r = UNNotificationRequest(identifier: nomeId(a.n("chat"), a.n("argomento")), content: c, trigger: nil)
        centro.requestAuthorization(options: [.alert, .sound]) { si, _ in if si { centro.add(r) } }
    }

    /// La chat e' aperta davanti agli occhi: il suo avviso non serve piu'.
    func togli(_ chat: Int64, _ argomento: Int64) { centro?.removeDeliveredNotifications(withIdentifiers: [nomeId(chat, argomento), nomeId(chat, 0)]) }
    func togliTutti() { centro?.removeAllDeliveredNotifications() }

    // il motore ha gia' controllato che la chat non sia quella davanti: con la finestra aperta su un'altra, l'avviso si vede
    func userNotificationCenter(_ c: UNUserNotificationCenter, willPresent n: UNNotification, withCompletionHandler fai: @escaping (UNNotificationPresentationOptions) -> Void) { fai([.banner, .sound]) }

    func userNotificationCenter(_ c: UNUserNotificationCenter, didReceive r: UNNotificationResponse, withCompletionHandler fatto: @escaping () -> Void) {
        let i = r.notification.request.content.userInfo
        let chat = (i["chat"] as? NSNumber)?.int64Value ?? 0, argomento = (i["argomento"] as? NSNumber)?.int64Value ?? 0
        DispatchQueue.main.async {
            delegato.mostra()
            if chat != 0 { Finestra.io.apriDaFuori(chat, argomento) }
            fatto()
        }
    }
}
