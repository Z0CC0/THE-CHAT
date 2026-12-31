// LE ICONE: gli stessi tracciati di `ui/icone.slint`, su 24 punti, tratto 1,7, estremi tondi. macOS li legge come SVG.
// Niente SF Symbols: cambierebbero l'aspetto.
import AppKit
import SwiftUI

enum Icona: String {
    case freccine = "M12 6l-6 6 6 6 M18.5 6l-6 6 6 6"
    case impostazioni = "M12 8.8a3.2 3.2 0 1 0 0 6.4a3.2 3.2 0 1 0 0 -6.4z M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"
    case whatsapp = "M3.5 20.5l1.3-4.4a8.6 8.6 0 1 1 3.3 3.2z M9 8.2c-1 1.2-.3 3 1.5 4.8s3.7 2.6 4.9 1.6l-1.9-1.7-1.2.8c-.9-.4-1.7-1.2-2.1-2.1l.8-1.2z"
    case telegram = "M21 4L3 11.2l5.5 2.1L18 7l-7 7.6 6.3 4.7z M8.5 13.3V19l2.9-3.3"
    case spunta = "M5 12.5l4.5 4.5L19 7"
    case spunte = "M1.5 12.5l4.5 4.5L15.5 7 M11.5 16l1 1L22 7"
    case indietro = "M14.5 6l-6 6 6 6"
    case avanti = "M9.5 6l6 6 -6 6"
    case chiudi = "M6 6l12 12M18 6L6 18"
    case corri = "M8 5.5v13l10.5-6.5z"
    case pausa = "M9 6v12M15 6v12"
    case suono = "M4 9.5v5h3.5l4.5 4v-13l-4.5 4z M15.5 9q2.5 3 0 6 M18 6.5q5 5.5 0 11"
    case muto = "M4 9.5v5h3.5l4.5 4v-13l-4.5 4z M16 9.5l5 5M21 9.5l-5 5"
    case archivio = "M3.5 5h17v4h-17z M5 9v10h14V9 M10 13h4"
    case piu = "M12 5v14M5 12h14"

    private static var pronte: [String: NSImage] = [:]

    func immagine(_ misura: CGFloat) -> NSImage {
        let chiave = "\(misura) \(rawValue)"
        if let i = Icona.pronte[chiave] { return i }
        let i = Icona.svg("<g fill=\"none\" stroke=\"black\" stroke-width=\"1.7\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"\(rawValue)\"/></g>", 24, misura)
        i.isTemplate = true
        Icona.pronte[chiave] = i
        return i
    }

    static func svg(_ corpo: String, _ punti: Double, _ misura: CGFloat) -> NSImage {
        // disegnata al doppio e mostrata alla misura giusta: nitida sul Retina
        let t = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"\(misura * 2)\" height=\"\(misura * 2)\" viewBox=\"0 0 \(punti) \(punti)\">\(corpo)</svg>"
        let i = NSImage(data: Data(t.utf8)) ?? NSImage()
        i.size = NSSize(width: misura, height: misura)
        return i
    }

    /// Il segno di THE CHAT: due nuvolette, le stesse di `IconaNuvolette` e dell'icona dell'app.
    static func nuvolette(_ misura: CGFloat) -> NSImage {
        let dietro = "M26.4 19.4l-1.5-5.1a9 9 0 1 0-3.6 3.6z", davanti = "M1 26.6l1.5-5.1a9 9 0 1 1 3.6 3.6z"
        func n(_ d: String, _ c: String, _ b: Double) -> String { "<path d=\"\(d)\" fill=\"\(c)\" stroke=\"\(c)\" stroke-width=\"\(b)\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>" }
        let puntini = [6.2, 10.4, 14.6].map { "<circle cx=\"\($0)\" cy=\"17.2\" r=\"1.5\" fill=\"#ff1f1f\"/>" }.joined()
        return svg(n(dietro, "#ff1f1f", 1) + n(davanti, "#000000", 3.6) + n(davanti, "#ffffff", 1) + puntini, 27.4, misura)
    }
}

struct Tratto: View {
    let icona: Icona
    var misura: CGFloat = 16
    let colore: Color
    var body: some View {
        Image(nsImage: icona.immagine(misura)).renderingMode(.template).foregroundStyle(colore).frame(width: misura, height: misura)
    }
}
