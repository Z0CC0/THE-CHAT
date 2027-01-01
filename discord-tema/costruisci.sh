#!/bin/zsh
# IL TEMA DI DISCORD: la libreria di Sunbird (https://github.com/sunbird-tools/sunbird, EUPL-1.2) ridotta al solo aspetto.
#   discord-tema/costruisci.sh [cartella col codice di Sunbird gia' scaricato]
# Fuori restano lo sblocco d'accesso, la scadenza, le funzioni dello staff, Krisp, i messaggi, la rete, i plugin e gli aggiornamenti:
# `solo-aspetto.patch` monta soltanto i pezzi che disegnano un tema. Esce target/discord-tema/libphoenix.dylib.
set -euo pipefail
cd "${0:A:h:h}"; R="$PWD"
VERSIONE=71b30a9881a88d373fae54615b5c05c5b21d4e3c
export DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}" MACOSX_DEPLOYMENT_TARGET=15.0
export PATH="$PATH:/opt/homebrew/bin:/opt/homebrew/opt/rustup/bin:$HOME/.cargo/bin"
Q="$R/target/discord-tema"; mkdir -p "$Q"
[[ -d "$Q/sorgente" ]] || git clone -q "${1:-https://github.com/sunbird-tools/sunbird}" "$Q/sorgente"
git -C "$Q/sorgente" checkout -q --force "$VERSIONE"
git -C "$Q/sorgente" apply "$R/discord-tema/solo-aspetto.patch"
(cd "$Q/sorgente" && cargo build --release --locked -p phoenix-loader --target-dir "$Q/fatto" --config "build.rustflags=['--remap-path-prefix=$HOME=casa', '--remap-path-prefix=$Q=discord-tema', '-Cstrip=symbols']")
cp "$Q/fatto/release/libphoenix.dylib" "$Q/libphoenix.dylib"
# il nome che si porta dentro e' la cartella dove e' nata: fuori di qui non deve andare
install_name_tool -id @rpath/libphoenix.dylib "$Q/libphoenix.dylib" 2>/dev/null
if grep -qa "$HOME" "$Q/libphoenix.dylib"; then echo "nella libreria resta un percorso personale"; exit 1; fi
echo "pronta: $Q/libphoenix.dylib ($(du -h "$Q/libphoenix.dylib" | cut -f1 | tr -d ' '))"
