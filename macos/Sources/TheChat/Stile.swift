// LO STILE: i colori, le misure e i tempi di `ui/tema.slint`. 1 px di Slint = 1 punto.
import AppKit
import CoreText
import SwiftUI

extension Color {
    init(hex: UInt32) {
        self.init(.sRGB, red: Double((hex >> 16) & 0xff) / 255, green: Double((hex >> 8) & 0xff) / 255, blue: Double(hex & 0xff) / 255)
    }
    /// Bianco velato: l'ultimo byte di `#ffffffXX`.
    static func velo(_ a: UInt32) -> Color { Color(.sRGB, white: 1, opacity: Double(a) / 255) }
}

enum Tema {
    static let rosso = Color(hex: 0xff1f1f)
    static let rossoSopra = Color(hex: 0xd91414)
    static let rossoErrore = Color(hex: 0xff453a)
    static let nero = Color(hex: 0x000000)
    static let bianco = Color(hex: 0xffffff)
    static let testo = Color(hex: 0xf5f5f7)
    static let testoFioco = Color(hex: 0x98989d)
    static let scelto = Color.velo(0x55)   // il testo scelto col mouse
    static let testoSpento = Color(hex: 0x6e6e73)
    static let grigioC7 = Color(hex: 0xc7c7cc)
    static let filo = bianco
    static let filoScatola = Color.velo(0x47)
    static let filoPillola = Color.velo(0x29)
    static let filoFioco = Color.velo(0x12)
    static let velo04 = Color.velo(0x0a)
    static let velo07 = Color.velo(0x12)
    static let velo08 = Color.velo(0x14)
    static let velo10 = Color.velo(0x1a)
    static let velo14 = Color.velo(0x24)
    static let menuFondo = Color(hex: 0x0d0d0f)
    static let dettoFondo = Color(hex: 0x1c1c1e)
    static let sopraFoto = Color(.sRGB, white: 0, opacity: Double(0xb0) / 255)
    static let raggioP: CGFloat = 6
    static let raggio: CGFloat = 7
    static let raggioM: CGFloat = 10
    static let raggioG: CGFloat = 14
    static let foglio = Animation.timingCurve(0.32, 0.72, 0, 1, duration: 0.22)
}

enum Carattere {
    /// Inter, dal pacchetto dell'app. Si registra solo per questo processo.
    static let pronto: Bool = {
        guard let f = Risorse.file("Inter.ttf") else { return false }
        CTFontManagerRegisterFontsForURL(f as CFURL, .process, nil)
        return NSFont(name: "Inter-Regular_Medium", size: 12) != nil
    }()

    static func ns(_ misura: CGFloat, _ peso: Int = 500) -> NSFont {
        let nome = switch peso { case 800: "Inter-Regular_ExtraBold"; case 700: "Inter-Regular_Bold"; case 600: "Inter-Regular_SemiBold"; default: "Inter-Regular_Medium" }
        if pronto, let f = NSFont(name: nome, size: misura) { return f }
        return .systemFont(ofSize: misura, weight: peso >= 800 ? .heavy : peso == 700 ? .bold : peso == 600 ? .semibold : .medium)
    }
}

extension Font {
    /// Il carattere del testo: Inter, peso 500 se non si dice altro.
    static func inter(_ misura: CGFloat, _ peso: Int = 500) -> Font { Font(Carattere.ns(misura, peso) as CTFont) }
    /// Le ore: larghezza fissa. Consolas sul PC, SF Mono qui.
    static func ore(_ misura: CGFloat = 11, _ peso: Font.Weight = .semibold) -> Font { .system(size: misura, weight: peso, design: .monospaced) }
}

/// I file dentro l'app (`Contents/Resources`).
enum Risorse {
    static func file(_ nome: String) -> URL? {
        guard let u = Bundle.main.resourceURL?.appendingPathComponent(nome), FileManager.default.fileExists(atPath: u.path) else { return nil }
        return u
    }
}

extension View {
    /// Un bordo dentro la misura, come `border-width` di Slint.
    func bordo(_ colore: Color, _ raggio: CGFloat, _ largo: CGFloat = 1) -> some View {
        overlay(RoundedRectangle(cornerRadius: raggio, style: .circular).strokeBorder(colore, lineWidth: largo).allowsHitTesting(false))
    }
    func fondo(_ colore: Color, _ raggio: CGFloat) -> some View { background(RoundedRectangle(cornerRadius: raggio, style: .circular).fill(colore)) }
    func tagliata(_ raggio: CGFloat) -> some View { clipShape(RoundedRectangle(cornerRadius: raggio, style: .circular)) }
}
