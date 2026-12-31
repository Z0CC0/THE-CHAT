// IL CANALE COL MOTORE: una richiesta HTTP a 127.0.0.1, JSON all'andata e al ritorno. Come `src/canale.rs`.
// Un socket solo per richiesta: cosi' si sa subito se il motore e' spento o se alla porta c'e' un altro.
import CryptoKit
import Foundation

typealias O = [String: Any]

/// Come si leggono gli oggetti: cio' che manca vale vuoto. Gli id sono interi a 64 bit, mai `Double`.
extension Dictionary where Key == String, Value == Any {
    func t(_ k: String) -> String { self[k] as? String ?? "" }
    func n(_ k: String) -> Int64 { intero(k) ?? 0 }
    func intero(_ k: String) -> Int64? { (self[k] as? NSNumber)?.int64Value }
    func b(_ k: String) -> Bool { (self[k] as? NSNumber)?.boolValue ?? false }
    func o(_ k: String) -> O? { self[k] as? O }
    func lista(_ k: String) -> [O] { self[k] as? [O] ?? [] }
    func parole(_ k: String) -> [String] { self[k] as? [String] ?? [] }
    func con(_ k: String, _ v: Any) -> O { var x = self; x[k] = v; return x }
}

enum Muto: Error { case spento, altro }

enum Canale {
    /// `THECHAT_PORT`, o 8797. Una porta scritta male non deve finire su un'altra: allora 0, che non risponde mai.
    static let porta: UInt16 = {
        guard let v = ProcessInfo.processInfo.environment["THECHAT_PORT"], !v.isEmpty else { return 8797 }
        return v.allSatisfy { ("0"..."9").contains($0) } ? UInt16(v) ?? 0 : 0
    }()

    /// La chiave della finestra, se chi risponde alla porta dimostra di averla: come `src/chiave.rs` e `src/canale.rs`.
    private static func riconosci() throws -> String {
        let ciao = SymmetricKey(size: .bits128).withUnsafeBytes { $0.map { String(format: "%02x", $0) }.joined() }
        guard let chi = try manda("/who?hello=\(ciao)", nil, "") else { throw Muto.altro }
        let detta = ProcessInfo.processInfo.environment["THECHAT_DATA"] ?? ""
        let cartella = detta.isEmpty ? NSHomeDirectory() + "/Library/Application Support/THE CHAT" : detta
        guard let k = try? String(contentsOfFile: cartella + "/finestra.key", encoding: .utf8), k.count == 32, k.allSatisfy(\.isHexDigit) else { throw Muto.altro }
        let prova = HMAC<SHA256>.authenticationCode(for: Data(ciao.utf8), using: SymmetricKey(data: Data(k.utf8))).map { String(format: "%02x", $0) }.joined()
        guard chi.t("window_proof") == prova else { throw Muto.altro }
        return "X-Thechat-Finestra: \(k)\r\n"
    }

    /// Aspetta la risposta: MAI dal filo dell'interfaccia. Se il motore cambia fra il saluto e la domanda, rifiuta: si riprova.
    static func chiedi(_ via: String, _ corpo: O) throws -> O {
        for _ in 0..<10 {
            if let o = try manda(via, corpo, riconosci()) { return o }
            usleep(50_000)
        }
        throw Muto.altro
    }

    /// `nil` se il motore rifiuta la chiave (403). Senza corpo e' un GET.
    private static func manda(_ via: String, _ corpo: O?, _ testata: String) throws -> O? {
        guard porta != 0, let dati = corpo == nil ? Data() : try? JSONSerialization.data(withJSONObject: corpo!) else { throw Muto.altro }
        let s = socket(AF_INET, SOCK_STREAM, 0)
        guard s >= 0 else { throw Muto.spento }
        defer { close(s) }
        var uno: Int32 = 1
        setsockopt(s, SOL_SOCKET, SO_NOSIGPIPE, &uno, socklen_t(MemoryLayout<Int32>.size))
        _ = fcntl(s, F_SETFD, FD_CLOEXEC)
        var a = sockaddr_in()
        a.sin_family = sa_family_t(AF_INET)
        a.sin_port = porta.bigEndian
        a.sin_addr.s_addr = inet_addr("127.0.0.1")
        let dentro = withUnsafePointer(to: &a) { $0.withMemoryRebound(to: sockaddr.self, capacity: 1) { connect(s, $0, socklen_t(MemoryLayout<sockaddr_in>.size)) } }
        guard dentro == 0 else { throw Muto.spento }
        let testa = "\(corpo == nil ? "GET" : "POST") \(via) HTTP/1.1\r\nHost: 127.0.0.1:\(porta)\r\nContent-Type: application/json\r\nContent-Length: \(dati.count)\r\n\(testata)Connection: close\r\n\r\n"
        let tutto = Data(testa.utf8) + dati
        try tutto.withUnsafeBytes { p in
            var fatti = 0
            while fatti < p.count {
                let n = write(s, p.baseAddress! + fatti, p.count - fatti)
                if n < 0 && errno == EINTR { continue }
                guard n > 0 else { throw Muto.spento }
                fatti += n
            }
        }
        var arrivato = Data(), pezzo = [UInt8](repeating: 0, count: 64 << 10)
        while true {
            let n = read(s, &pezzo, pezzo.count)
            if n < 0 && errno == EINTR { continue }
            guard n >= 0 else { throw Muto.spento }
            if n == 0 { break }
            arrivato.append(pezzo, count: n)
        }
        if arrivato.isEmpty { throw Muto.spento }   // si e' spento mentre rispondeva
        guard let fine = arrivato.range(of: Data("\r\n\r\n".utf8)), let o = try? JSONSerialization.jsonObject(with: arrivato[fine.upperBound...]) as? O else { throw Muto.altro }
        return arrivato.starts(with: Data("HTTP/1.1 403".utf8)) ? nil : o
    }
}
