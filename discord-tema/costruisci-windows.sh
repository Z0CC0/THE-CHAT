#!/bin/sh
# IL TEMA DI DISCORD, per Windows (da Git Bash): come `costruisci.sh`, che e' quello del Mac. Esce target/discord-tema/phoenix.dll.
#   sh discord-tema/costruisci-windows.sh [cartella col codice di Sunbird gia' scaricato]
set -eu
cd "$(dirname "$0")/.."; R="$(pwd)"
VERSIONE=71b30a9881a88d373fae54615b5c05c5b21d4e3c
Q="$R/target/discord-tema"; mkdir -p "$Q"
[ -d "$Q/sorgente" ] || git -c core.autocrlf=false clone -q "${1:-https://github.com/sunbird-tools/sunbird}" "$Q/sorgente"
git -C "$Q/sorgente" config core.autocrlf false
git -C "$Q/sorgente" checkout -q --force "$VERSIONE"
tr -d '\r' < discord-tema/solo-aspetto.patch > "$Q/solo-aspetto.patch"
git -C "$Q/sorgente" apply "$Q/solo-aspetto.patch"
# una dipendenza contiene un collegamento a una cartella, che git su Windows scarica come file di testo: lo si rifa' in una cache di
# Cargo tutta per questa costruzione
CARGO_HOME="$(cygpath -w "$Q/cargo")"; export CARGO_HOME
cd "$Q/sorgente"
cargo fetch -q --locked --target x86_64-pc-windows-msvc
for f in "$Q"/cargo/git/checkouts/sunhook-*/*/rust/sunhook-sys/shadowhook; do
  [ -f "$f" ] || continue
  rm "$f"
  MSYS2_ARG_CONV_EXCL='*' cmd /c mklink /J "$(cygpath -w "$f")" "$(cygpath -w "$(dirname "$f")/../../shadowhook")" > /dev/null
done
cargo build --release --locked -p phoenix-loader --target-dir "$(cygpath -w "$Q/fatto")" --config "build.rustflags=['--remap-path-prefix=$(cygpath -w "$Q")=discord-tema', '--remap-path-prefix=$(cygpath -w "$USERPROFILE")=casa', '-Cstrip=symbols', '-Ctarget-feature=+crt-static']"
cp "$Q/fatto/release/phoenix.dll" "$Q/phoenix.dll"
if grep -qaiF "$(basename "$USERPROFILE")" "$Q/phoenix.dll"; then echo "nella libreria resta un percorso personale"; exit 1; fi
echo "pronta: target/discord-tema/phoenix.dll ($(du -h "$Q/phoenix.dll" | cut -f1))"
