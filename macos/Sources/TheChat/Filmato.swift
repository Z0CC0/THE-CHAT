// LE GIF E I VIDEO: li legge AVFoundation. Per Telegram le gif sono filmati corti senza suono; quelle vere le legge ImageIO.
// Una gif alla volta. Ferma, o senza la finestra davanti, non pesa niente.
import AVFoundation
import AppKit
import ImageIO
import SwiftUI

private func siLegge(_ a: AVURLAsset) async -> Bool {
    guard (try? await a.load(.isPlayable)) == true, let v = try? await a.loadTracks(withMediaType: .video) else { return false }
    return !v.isEmpty
}

final class Filmato: @unchecked Sendable {   // solo sul filo principale
    enum Evento { case pronto, punto(tempo: Double, durata: Double, corre: Bool), illeggibile }

    // ---- la gif
    private(set) var lettoreGif: AVQueuePlayer?
    private var giro: AVPlayerLooper?
    private var fermaQuadri = Fermo()
    private var fileGif: URL?
    let telaGif = CALayer()
    private var numeroGif = 0

    private final class Fermo { var si = false }

    func gif(_ p: URL, davanti: Bool, _ fatto: @escaping (Bool) -> Void) {
        fermaGif()
        let questa = numeroGif
        let vera = (try? FileHandle(forReadingFrom: p))?.readData(ofLength: 4) == Data("GIF8".utf8)
        if vera {
            guard let s = CGImageSourceCreateWithURL(p as CFURL, nil), CGImageSourceGetCount(s) > 0 else { return fatto(false) }
            fileGif = p
            fatto(true)
            if davanti || Prove.inProva { giraQuadri() }
            return
        }
        Task { @MainActor in
            let a = AVURLAsset(url: p)
            let bene = await siLegge(a)
            guard questa == numeroGif else { return }
            guard bene else { return fatto(false) }
            let q = AVQueuePlayer()
            q.isMuted = true
            q.preventsDisplaySleepDuringVideoPlayback = false
            giro = AVPlayerLooper(player: q, templateItem: AVPlayerItem(asset: a))
            lettoreGif = q
            fatto(true)
            if davanti || Prove.inProva { q.play() }
        }
    }

    private func giraQuadri() {
        guard let p = fileGif else { return }
        fermaQuadri.si = true
        let f = Fermo()
        fermaQuadri = f
        CGAnimateImageAtURLWithBlock(p as CFURL, nil) { [weak self] _, i, ferma in
            if f.si { ferma.pointee = true; return }
            CATransaction.begin()
            CATransaction.setDisableActions(true)
            self?.telaGif.contents = i
            CATransaction.commit()
        }
    }

    func fermaGif() {
        numeroGif += 1
        lettoreGif?.pause()
        giro?.disableLooping()
        (lettoreGif, giro, fileGif) = (nil, nil, nil)
        fermaQuadri.si = true
        telaGif.contents = nil
    }

    /// La finestra e' tornata davanti, o se n'e' andata.
    func davanti(_ si: Bool) {
        if Prove.inProva { return }
        if si { lettoreGif?.play() } else { lettoreGif?.pause() }
        if fileGif != nil { if si { if fermaQuadri.si { giraQuadri() } } else { fermaQuadri.si = true } }
    }

    // ---- il video nel visore
    private(set) var lettore: AVPlayer?
    private var dice: ((Evento) -> Void)?
    private var orologio: Any?
    private var occhi: [NSKeyValueObservation] = []
    private var fine: NSObjectProtocol?
    private var finito = false
    private var numeroVideo = 0

    func video(_ p: URL, muto: Bool, _ dice: @escaping (Evento) -> Void) {
        fermaVideo()
        let questo = numeroVideo
        self.dice = dice
        Task { @MainActor in
            let a = AVURLAsset(url: p)
            let bene = await siLegge(a)
            guard questo == numeroVideo else { return }
            guard bene else { return dice(.illeggibile) }
            monta(a, questo, muto, dice)
        }
    }

    private func monta(_ a: AVURLAsset, _ questo: Int, _ muto: Bool, _ dice: @escaping (Evento) -> Void) {
        let i = AVPlayerItem(asset: a), l = AVPlayer(playerItem: i)
        l.isMuted = muto || Prove.inProva   // una prova non fa rumore
        l.actionAtItemEnd = .pause
        lettore = l
        occhi = [
            i.observe(\.status) { [weak self] i, _ in DispatchQueue.main.async { guard let self, questo == self.numeroVideo else { return }; if i.status == .failed { dice(.illeggibile) } else if i.status == .readyToPlay { self.punto() } } },
            l.observe(\.timeControlStatus) { [weak self] _, _ in DispatchQueue.main.async { if questo == self?.numeroVideo { self?.punto() } } },
        ]
        orologio = l.addPeriodicTimeObserver(forInterval: CMTime(value: 1, timescale: 5), queue: .main) { [weak self] _ in self?.punto() }
        fine = NotificationCenter.default.addObserver(forName: AVPlayerItem.didPlayToEndTimeNotification, object: i, queue: .main) { [weak self] _ in self?.finito = true; self?.punto() }
        dice(.pronto)
        l.play()
    }

    private func punto() {
        guard let l = lettore, let i = l.currentItem else { return }
        let d = i.duration.seconds
        dice?(.punto(tempo: l.currentTime().seconds, durata: d.isFinite ? d : 0, corre: l.rate != 0))
    }

    /// Alla fine, ricomincia.
    func pausa() {
        guard let l = lettore else { return }
        if finito { finito = false; l.seek(to: .zero); l.play() } else if l.rate == 0 { l.play() } else { l.pause() }
    }
    func salta(_ dove: Double) {
        guard let l = lettore, let d = l.currentItem?.duration.seconds, d.isFinite else { return }
        finito = false
        l.seek(to: CMTime(seconds: min(max(dove, 0), 1) * d, preferredTimescale: 600), toleranceBefore: .zero, toleranceAfter: .zero) { [weak self] _ in DispatchQueue.main.async { self?.punto() } }
    }
    func muto(_ si: Bool) { lettore?.isMuted = si || Prove.inProva }

    func fermaVideo() {
        numeroVideo += 1
        if let orologio { lettore?.removeTimeObserver(orologio) }
        if let fine { NotificationCenter.default.removeObserver(fine) }
        lettore?.pause()
        (lettore, orologio, fine, dice, finito) = (nil, nil, nil, nil, false)
        occhi = []
    }
}

/// Dove si vede un filmato: solo i quadri, i controlli sono i nostri.
struct Schermo: NSViewRepresentable {
    enum Cosa { case gif, video }
    let cosa: Cosa

    final class Vista: NSView {
        override init(frame: NSRect) { super.init(frame: frame); wantsLayer = true; layer = CALayer() }
        required init?(coder: NSCoder) { nil }
        override func hitTest(_ p: NSPoint) -> NSView? { nil }
        override func layout() {
            super.layout()
            CATransaction.begin(); CATransaction.setDisableActions(true)
            layer?.sublayers?.forEach { $0.frame = bounds }
            CATransaction.commit()
        }
    }

    func makeNSView(context: Context) -> Vista {
        let v = Vista(), f = Finestra.io.filmato
        if let l = cosa == .gif ? f.lettoreGif : f.lettore {
            let p = AVPlayerLayer(player: l)
            p.videoGravity = .resizeAspect
            v.layer?.addSublayer(p)
            Prove.schermo = p
        } else if cosa == .gif {
            f.telaGif.contentsGravity = .resizeAspect
            v.layer?.addSublayer(f.telaGif)
        }
        return v
    }
    func updateNSView(_ v: Vista, context: Context) { v.needsLayout = true }
}
