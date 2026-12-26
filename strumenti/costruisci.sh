#!/bin/sh
# Costruisce tutto: finestra, motore e terminale (Rust), e il ponte di WhatsApp (Go). Con «finta», anche i servizi finti delle prove.
# Gli eseguibili aperti non si possono riscrivere: si spostano, e li sostituisce il prossimo avvio.
cd "$(dirname "$0")/.." || exit 1
PATH="$PATH:/c/Program Files/Go/bin"
mkdir -p target/release target/finta
for x in the-chat thechat-engine thechat thechat-whatsapp; do
  [ -f "target/release/$x.exe" ] && mv -f "target/release/$x.exe" "target/release/$x.prima" 2>/dev/null
done
# negli eseguibili non restano i percorsi di chi costruisce
CASA="$(cygpath -w "$USERPROFILE")"
cargo build --release --config "target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$CASA=casa', '--remap-path-prefix=$(pwd -W | tr / '\\')=the-chat']" & A=$!
sh whatsapp/costruisci.sh ../target/release/thechat-whatsapp.exe -ldflags "-s -w -H=windowsgui" & B=$!
if [ "$1" = finta ]; then wait $B; sh whatsapp/costruisci.sh ../target/finta/wa-finta.exe -tags finta & C=$!; fi
wait $A && [ -f target/release/thechat-whatsapp.exe ] && { [ -z "$C" ] || wait "$C"; }
