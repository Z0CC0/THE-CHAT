// IL MOTORE: un processo a parte (`thechat-engine`), accanto a questo programma. Lo avvia la finestra e si spegne con lei.
import Foundation

enum Motore {
    private static var mio: Process?
    private static let turno = NSLock()
    private static var chiuso = false

    /// La finestra si sta chiudendo: un motore che si spegne non va riacceso.
    static var chiudo: Bool { turno.withLock { chiuso } }
    static func nonRiaccendere() { turno.withLock { chiuso = true } }

    /// Sa di essere nato da qui (`THECHAT_FINESTRA`): si spegne con la finestra.
    static func avvia() {
        turno.withLock {
            guard !chiuso, mio?.isRunning != true, let qui = Bundle.main.executableURL else { return }
            let p = Process()
            p.executableURL = qui.deletingLastPathComponent().appendingPathComponent("thechat-engine")
            p.environment = ProcessInfo.processInfo.environment.merging(["THECHAT_FINESTRA": "1"]) { $1 }
            p.standardInput = FileHandle.nullDevice
            p.standardOutput = FileHandle.nullDevice
            p.standardError = FileHandle.nullDevice
            if (try? p.run()) != nil { mio = p }
        }
    }

    /// Lo spegne e aspetta che sia finito davvero: dopo la chiusura non deve restare nessun processo.
    static func spegni() {
        nonRiaccendere()
        let sentito = (try? Canale.chiedi("/spegni", [:])) != nil
        guard let p = turno.withLock({ mio }) else { return }
        // chiude con garbo i due database: al massimo una ventina di secondi. Se non risponde ancora, non ha niente da chiudere
        let fine = Date().addingTimeInterval(sentito ? 25 : 0)
        while p.isRunning && Date() < fine { usleep(20_000) }
        if p.isRunning { p.terminate(); p.waitUntilExit() }
    }
}
