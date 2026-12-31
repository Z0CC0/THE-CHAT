// swift-tools-version:6.0
// THE CHAT per macOS: la finestra in SwiftUI. Il motore, il terminale e il ponte di WhatsApp sono gli stessi di Windows.
// Si costruisce con `costruisci.sh`.
import PackageDescription

let package = Package(
    name: "TheChat",
    platforms: [.macOS(.v15)],
    targets: [
        .executableTarget(name: "TheChat", path: "Sources/TheChat", swiftSettings: [.swiftLanguageMode(.v5)])
    ]
)
