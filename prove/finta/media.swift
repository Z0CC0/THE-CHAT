import AppKit; import AVFoundation; import ImageIO; import UniformTypeIdentifiers
// I file di prova per `prove/finestra.py`: una foto, un mp4 di 3 secondi, una gif vera.   media <cartella>
let d = URL(fileURLWithPath: CommandLine.arguments[1])
func quadro(_ w: Int, _ h: Int, _ t: Double) -> CGImage {
    let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue)!
    c.setFillColor(CGColor(red: 0.2, green: 0.4 + t / 3, blue: 0.7, alpha: 1)); c.fill(CGRect(x: 0, y: 0, width: w, height: h))
    c.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1)); c.fillEllipse(in: CGRect(x: Double(w - 80) * t, y: Double(h) / 2 - 40, width: 80, height: 80)); return c.makeImage()!
}
let j = CGImageDestinationCreateWithURL(d.appendingPathComponent("mare.jpg") as CFURL, UTType.jpeg.identifier as CFString, 1, nil)!
CGImageDestinationAddImage(j, quadro(1600, 1000, 0.5), nil); CGImageDestinationFinalize(j)
let g = CGImageDestinationCreateWithURL(d.appendingPathComponent("vera.gif") as CFURL, UTType.gif.identifier as CFString, 10, nil)!
CGImageDestinationSetProperties(g, [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFLoopCount: 0]] as CFDictionary)
for i in 0..<10 { CGImageDestinationAddImage(g, quadro(320, 200, Double(i) / 9), [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFDelayTime: 0.1]] as CFDictionary) }
CGImageDestinationFinalize(g)
let u = d.appendingPathComponent("gatto.mp4"); try? FileManager.default.removeItem(at: u)
let w = try! AVAssetWriter(outputURL: u, fileType: .mp4), i = AVAssetWriterInput(mediaType: .video, outputSettings: [AVVideoCodecKey: AVVideoCodecType.h264, AVVideoWidthKey: 640, AVVideoHeightKey: 360])
let a = AVAssetWriterInputPixelBufferAdaptor(assetWriterInput: i, sourcePixelBufferAttributes: nil); w.add(i); w.startWriting(); w.startSession(atSourceTime: .zero)
for n in 0..<90 { while !i.isReadyForMoreMediaData { usleep(1000) }
    var b: CVPixelBuffer?; CVPixelBufferCreate(nil, 640, 360, kCVPixelFormatType_32BGRA, [kCVPixelBufferIOSurfacePropertiesKey: [:]] as CFDictionary, &b); CVPixelBufferLockBaseAddress(b!, [])
    let q = quadro(640, 360, Double(n) / 89).dataProvider!.data! as Data; let r = CVPixelBufferGetBytesPerRow(b!), s = q.count / 360
    q.withUnsafeBytes { p in for y in 0..<360 { memcpy(CVPixelBufferGetBaseAddress(b!)! + y * r, p.baseAddress! + y * s, min(r, s)) } }
    CVPixelBufferUnlockBaseAddress(b!, []); a.append(b!, withPresentationTime: CMTime(value: CMTimeValue(n), timescale: 30)) }
i.markAsFinished(); let sem = DispatchSemaphore(value: 0); w.finishWriting { sem.signal() }; sem.wait(); print(w.status == .completed)
