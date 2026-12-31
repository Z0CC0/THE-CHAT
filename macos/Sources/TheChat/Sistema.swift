// CIO' CHE LA FINESTRA CHIEDE A macOS: file da scegliere e da aprire, immagini, codice QR. Come `src/sistema.rs`.
import AppKit
import CoreImage
import ImageIO
import UniformTypeIdentifiers

enum Sistema {
    /// Foto, video, audio e documenti senza macro: gli unici che un clic apre.
    static let daAprire: Set<String> = ["jpg", "jpeg", "png", "webp", "gif", "mp4", "mov", "webm", "mp3", "m4a", "ogg", "oga", "pdf", "txt", "csv", "docx", "xlsx", "pptx", "odt", "ods", "zip"]

    static func eFile(_ p: URL) -> Bool { (try? p.resourceValues(forKeys: [.isRegularFileKey]))?.isRegularFile == true }

    /// La quarantena, come fanno i browser: macOS avvisa prima di avviare un programma arrivato da fuori. Chi copia il file la porta con se'.
    static func daInternet(_ p: URL) {
        var p = p, v = URLResourceValues()
        v.quarantineProperties = [kLSQuarantineTypeKey as String: kLSQuarantineTypeInstantMessageAttachment as String, kLSQuarantineAgentNameKey as String: "THE CHAT"]
        try? p.setResourceValues(v)
    }

    static func mostraNellaCartella(_ p: URL) {
        guard eFile(p) else { return }
        daInternet(p)
        if Prove.annota("cartella", p.lastPathComponent) { return }
        NSWorkspace.shared.activateFileViewerSelecting([p])
    }

    /// Tutto cio' che non e' nell'elenco si mostra nella sua cartella: un file arrivato in una chat puo' essere un programma,
    /// e non deve partire con un clic.
    static func apri(_ p: URL) {
        guard eFile(p) else { return }
        guard daAprire.contains(p.pathExtension.lowercased()) else { return mostraNellaCartella(p) }
        daInternet(p)
        if Prove.annota("apri", p.lastPathComponent) { return }
        NSWorkspace.shared.open(p)
    }

    static func apriSito(_ t: String) {
        if Prove.annota("sito", t) { return }
        if let u = URL(string: t) { NSWorkspace.shared.open(u) }
    }

    static func copia(_ t: String) {
        if Prove.annota("copia", t) { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(t, forType: .string)
    }

    static func scegliFile(_ fai: @escaping (URL) -> Void) {
        if Prove.annota("scegli", "") { return }
        let p = NSOpenPanel()
        p.canChooseDirectories = false
        p.allowsMultipleSelection = false
        mostra(p) { if let u = p.url { fai(u) } }
    }

    static func scegliDove(_ nome: String, _ fai: @escaping (URL) -> Void) {
        if Prove.annota("salva", nome) { return }
        let p = NSSavePanel()
        p.nameFieldStringValue = nome
        p.isExtensionHidden = false
        mostra(p) { if let u = p.url { fai(u) } }
    }

    private static func mostra(_ p: NSSavePanel, _ fai: @escaping () -> Void) {
        guard let f = delegato.finestra, f.isVisible else { return }
        p.beginSheetModal(for: f) { if $0 == .OK { fai() } }
    }

    /// Copia un file dove ha detto la persona, che ha gia' confermato se c'era qualcosa.
    static func salva(_ da: URL, in a: URL) -> Bool {
        daInternet(da)
        let fm = FileManager.default
        do {
            if fm.fileExists(atPath: a.path) {
                let accanto = a.deletingLastPathComponent().appendingPathComponent(".\(UUID().uuidString)")
                defer { try? fm.removeItem(at: accanto) }
                try fm.copyItem(at: da, to: accanto)
                _ = try fm.replaceItemAt(a, withItemAt: accanto, options: .usingNewMetadataOnly)
            } else { try fm.copyItem(at: da, to: a) }
            daInternet(a)
            return true
        } catch { return false }
    }

    // ---- le immagini: si leggono gia' rimpicciolite, senza passare dalla misura intera

    static func rimpicciolita(_ p: URL, _ lato: Int) -> NSImage? {
        guard let s = CGImageSourceCreateWithURL(p as CFURL, [kCGImageSourceShouldCache: false] as CFDictionary) else { return nil }
        let scelte: [CFString: Any] = [kCGImageSourceCreateThumbnailFromImageAlways: true, kCGImageSourceCreateThumbnailWithTransform: true, kCGImageSourceShouldCacheImmediately: true, kCGImageSourceThumbnailMaxPixelSize: lato]
        return CGImageSourceCreateThumbnailAtIndex(s, 0, scelte as CFDictionary).map { NSImage(cgImage: $0, size: NSSize(width: $0.width, height: $0.height)) }
    }

    /// L'immagine minuscola arrivata col messaggio, un po' sfocata: ingrandita non deve mostrare i quadretti.
    static func mini(_ base64: String) -> NSImage? {
        guard let d = Data(base64Encoded: base64), let s = CGImageSourceCreateWithData(d as CFData, nil), let i = CGImageSourceCreateImageAtIndex(s, 0, nil) else { return nil }
        let (l, a) = (i.width, i.height)
        guard l > 0, a > 0, l * a <= 250_000, let c = CGContext(data: nil, width: l, height: a, bitsPerComponent: 8, bytesPerRow: l * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else { return nil }
        c.draw(i, in: CGRect(x: 0, y: 0, width: l, height: a))
        guard let p = c.data?.assumingMemoryBound(to: UInt8.self) else { return nil }
        // una gaussiana di 1,2 punti, prima per righe e poi per colonne
        let pesi = (-3...3).map { exp(-Double($0 * $0) / (2 * 1.2 * 1.2)) }, somma = pesi.reduce(0, +)
        for (quanti, passo, righe, salto) in [(l, 4, a, l * 4), (a, l * 4, l, 4)] {
            var riga = [Double](repeating: 0, count: quanti)
            for r in 0..<righe { for canale in 0..<3 {
                let base = r * salto + canale
                for x in 0..<quanti { riga[x] = zip(-3...3, pesi).reduce(0) { $0 + $1.1 * Double(p[base + min(max(x + $1.0, 0), quanti - 1) * passo]) } / somma }
                for x in 0..<quanti { p[base + x * passo] = UInt8(min(255, max(0, riga[x].rounded()))) }
            } }
        }
        return c.makeImage().map { NSImage(cgImage: $0, size: NSSize(width: l, height: a)) }
    }

    /// Il codice QR col suo bordo bianco, a quadretti interi: ingrandito male non si inquadra.
    static func qr(_ testo: String) -> NSImage? {
        guard !testo.isEmpty, let f = CIFilter(name: "CIQRCodeGenerator") else { return nil }
        f.setValue(Data(testo.utf8), forKey: "inputMessage")
        f.setValue("L", forKey: "inputCorrectionLevel")
        guard let i = f.outputImage, let q = CIContext(options: [.useSoftwareRenderer: true, .cacheIntermediates: false]).createCGImage(i, from: i.extent) else { return nil }
        // Core Image lascia un quadretto di bordo, ne servono quattro
        let punto = 5, lato = (q.width + 6) * punto
        guard let c = CGContext(data: nil, width: lato, height: lato, bitsPerComponent: 8, bytesPerRow: lato, space: CGColorSpaceCreateDeviceGray(), bitmapInfo: CGImageAlphaInfo.none.rawValue) else { return nil }
        c.setFillColor(gray: 1, alpha: 1)
        c.fill(CGRect(x: 0, y: 0, width: lato, height: lato))
        c.interpolationQuality = .none
        c.draw(q, in: CGRect(x: 3 * punto, y: 3 * punto, width: q.width * punto, height: q.height * punto))
        return c.makeImage().map { NSImage(cgImage: $0, size: NSSize(width: lato, height: lato)) }
    }
}
