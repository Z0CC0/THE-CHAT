#!/bin/zsh
# COSTRUISCE THE CHAT PER IL MAC: finestra (Slint), motore e terminale (Rust), il ponte di WhatsApp (Go), e li compone in
# target/mac/THE CHAT.app, firmata.   macos/costruisci.sh            tutto
#                                      macos/costruisci.sh nativa     con la finestra in SwiftUI (`macos/Sources`) al posto di Slint
#                                      macos/costruisci.sh discord    l'edizione con Discord dentro, un'app a parte: target/mac/THE CHAT with Discord.app
#                                      macos/costruisci.sh discord mia   la stessa, ma si chiama THE CHAT: target/mac/mia/THE CHAT.app, per questo Mac
#                                      macos/costruisci.sh finta      anche i servizi finti delle prove
#                                      macos/costruisci.sh installa   e poi la mette in Applicazioni
#                                      macos/costruisci.sh pacco      e poi fa target/mac/THE-CHAT-<versione>-mac.zip, quello della release
#                                      macos/costruisci.sh adhoc      firma senza certificato, per collaudare
# Serve Xcode (non bastano i Command Line Tools), `brew install rust go python@3.13`, e tdlib/ fatta da strumenti/tdlib-mac.sh.
set -euo pipefail
cd "${0:A:h:h}"
R="$PWD"
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}" MACOSX_DEPLOYMENT_TARGET=15.0 CGO_ENABLED=0
export PATH="$PATH:/opt/homebrew/bin:/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin"
FIRMA="THE CHAT firma locale"
V="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
[ -f tdlib/libtdjson.dylib ] || { echo "manca tdlib/libtdjson.dylib: sh strumenti/tdlib-mac.sh <cartella di lavoro>" >&2; exit 1; }

# negli eseguibili non restano i percorsi di chi costruisce
FINESTRA=(--bin the-chat)
[[ " $* " == *" nativa "* ]] && FINESTRA=()
# l'edizione con Discord si costruisce in una cartella sua: l'altra non ne prende niente
NOME="THE CHAT"; ID=it.thechat.mac; DOVE=target; FILE=THE-CHAT
if [[ " $* " == *" discord "* ]]; then NOME="THE CHAT with Discord"; ID=it.thechat.mac.discord; DOVE=target/discord; FILE=THE-CHAT-with-Discord; FINESTRA+=(--features discord --target-dir "$DOVE"); fi
# cambia solo il nome: per macOS resta l'edizione con Discord, e permessi e accessi restano validi
IN=target/mac; if [[ "$DOVE" == target/discord && " $* " == *" mia "* ]]; then NOME="THE CHAT"; IN=target/mac/mia; fi
cargo build --release --bin thechat-engine --bin thechat $FINESTRA --config "target.aarch64-apple-darwin.rustflags=['--remap-path-prefix=$HOME=casa', '--remap-path-prefix=$R=the-chat', '-Cstrip=symbols']"
mkdir -p target/finta "$IN"
sh whatsapp/costruisci.sh "$R/$DOVE/release/thechat-whatsapp" -ldflags "-s -w"
if [[ " $* " == *" finta "* ]]; then
  sh whatsapp/costruisci.sh ../target/finta/wa-finta -tags finta
  (cd prove/finta && cargo build -q --target-dir "$R/target/finta")
fi
BIN=$DOVE/release/the-chat
if [[ " $* " == *" nativa "* ]]; then
  S=(--package-path macos --scratch-path target/swift -c release -Xswiftc -gnone -Xswiftc -file-prefix-map -Xswiftc "$R=the-chat")
  swift build $S
  BIN="$(swift build $S --show-bin-path)/TheChat"
fi

APP="$IN/$NOME.app"; C="$APP/Contents"
rm -rf "$APP"
mkdir -p "$C/MacOS" "$C/Frameworks" "$C/Resources"
strip -x -S "$BIN" -o "$C/MacOS/$NOME"
cp $DOVE/release/{thechat-engine,thechat,thechat-whatsapp} "$C/MacOS/"
cp tdlib/libtdjson.dylib "$C/Frameworks/"
cp macos/icona.icns LICENSE "$C/Resources/"
[[ " $* " == *" nativa "* ]] && cp ui/caratteri/Inter.ttf "$C/Resources/"   # in quella Slint e' gia' dentro
# l'incasso: la meta' di src/discord.m che gira dentro la copia di Discord
if [[ "$DOVE" == target/discord ]]; then
  mkdir -p "$C/Resources/discord"
  xcrun clang -arch arm64 -O2 -fobjc-arc -dynamiclib -install_name @rpath/libincasso.dylib -framework AppKit -framework QuartzCore -framework ApplicationServices src/incasso.m -o "$C/Resources/discord/libincasso.dylib"
  strip -x "$C/Resources/discord/libincasso.dylib"
fi
# il tema: la libreria la fa discord-tema/costruisci.sh. Senza, Discord si vede com'e'
TEMA=target/discord-tema/libphoenix.dylib
if [[ "$DOVE" == target/discord && -f "$TEMA" ]]; then
  mkdir -p "$C/Resources/discord"
  cp "$TEMA" discord-tema/themes.json discord-tema/LICENSE-EUPL-1.2.txt "$C/Resources/discord/"
  cp -R discord-tema/themes "$C/Resources/discord/"
fi
python3.13 strumenti/licenze.py $([[ "$DOVE" == target/discord ]] && echo discord) > "$C/Resources/THIRD-PARTY-LICENSES.txt"
cat > "$C/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>$NOME</string>
  <key>CFBundleDisplayName</key><string>$NOME</string>
  <key>CFBundleIdentifier</key><string>$ID</string>
  <key>CFBundleExecutable</key><string>$NOME</string>
  <key>CFBundleIconFile</key><string>icona</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$V</string>
  <key>CFBundleVersion</key><string>$V</string>
  <key>CFBundleDevelopmentRegion</key><string>en</string>
  <key>CFBundleLocalizations</key><array><string>en</string><string>it</string></array>
  <key>LSApplicationCategoryType</key><string>public.app-category.social-networking</string>
  <key>LSMinimumSystemVersion</key><string>15.0</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSMicrophoneUsageDescription</key><string>To record voice messages. The microphone is on only while you record.</string>
  <key>NSPrincipalClass</key><string>NSApplication</string>
  <key>LSEnvironment</key><dict><key>MallocSpaceEfficient</key><string>1</string></dict>
</dict>
</plist>
EOF

# la domanda del microfono la fa macOS, nella lingua del Mac
mkdir -p "$C/Resources/en.lproj" "$C/Resources/it.lproj"
echo '"NSMicrophoneUsageDescription" = "To record voice messages. The microphone is on only while you record.";' > "$C/Resources/en.lproj/InfoPlist.strings"
echo '"NSMicrophoneUsageDescription" = "Per registrare i messaggi vocali. Il microfono è acceso solo mentre registri.";' > "$C/Resources/it.lproj/InfoPlist.strings"

# nessun percorso personale, e niente che dipenda da Homebrew
for f in "$C"/MacOS/* "$C"/Frameworks/* "$C"/Resources/discord/*.dylib(N); do
  # si contano tutti: fermandosi ai primi, con `pipefail` la riga darebbe falso proprio quando sono tanti
  if [ "$(strings -a "$f" | grep -c "$HOME")" != 0 ]; then echo "$f: c'e' ancora un percorso di questo Mac" >&2; exit 1; fi
  if otool -L "$f" | grep -E '/opt/|/usr/local/'; then echo "$f: dipende da Homebrew" >&2; exit 1; fi
done

# LA FIRMA, dall'interno verso l'esterno. Con un certificato fisso macOS riconosce l'app anche dopo averla ricostruita.
if [[ " $* " == *" adhoc "* ]]; then FIRMA=-
elif ! security find-identity -p codesigning 2>/dev/null | grep -q "\"$FIRMA\""; then
  echo "attenzione: manca il certificato «$FIRMA»: firma ad hoc" >&2; FIRMA=-
fi
for x in Frameworks/libtdjson.dylib:it.thechat.mac.tdlib MacOS/thechat-whatsapp:it.thechat.mac.ponte MacOS/thechat:it.thechat.mac.terminale MacOS/thechat-engine:it.thechat.mac.motore; do
  codesign --force --sign "$FIRMA" -i "${x##*:}" "$C/${x%%:*}"
done
for x in libincasso:incasso libphoenix:tema; do
  if [ -f "$C/Resources/discord/${x%%:*}.dylib" ]; then codesign --force --sign "$FIRMA" -i "it.thechat.mac.discord.${x##*:}" "$C/Resources/discord/${x%%:*}.dylib"; fi
done
codesign --force --sign "$FIRMA" "$APP"
codesign --verify --deep --strict "$APP"
echo "pronta: $R/$APP ($(du -sh "$APP" | cut -f1 | tr -d ' '), versione $V)"

if [[ " $* " == *" pacco "* ]]; then
  Z="$IN/$FILE-$V-mac.zip"; PROVA="$(mktemp -d)"
  rm -f "$Z"
  ditto -c -k --norsrc --noextattr --noacl --keepParent "$APP" "$Z"
  ditto -x -k "$Z" "$PROVA"; codesign --verify --deep --strict "$PROVA/$NOME.app"; rm -rf "$PROVA"   # estratta, la firma vale ancora
  echo "pacco: $R/$Z ($(du -h "$Z" | cut -f1 | tr -d ' '))"
fi

if [[ " $* " == *" installa "* ]]; then
  if pgrep -xq "$NOME"; then echo "$NOME e' aperta: chiudila (Cmd+Q) e rilancia" >&2; exit 1; fi
  rm -rf "/Applications/$NOME.app"
  ditto "$APP" "/Applications/$NOME.app"
  echo "messa in Applicazioni"
fi
