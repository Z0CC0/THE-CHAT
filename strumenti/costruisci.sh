#!/bin/sh
# Costruisce tutto: finestra, motore e terminale (Rust), e il ponte di WhatsApp (Go).
#   sh strumenti/costruisci.sh            THE CHAT, in target/release
#   sh strumenti/costruisci.sh discord    THE CHAT with Discord, un'app a parte, in target/discord/release. Il tema di Discord lo fa prima
#                                         discord-tema/costruisci-windows.sh: senza, Discord si vede com'e'
#   ... finta                             anche i servizi finti delle prove
# Gli eseguibili aperti non si possono riscrivere: si spostano, e li sostituisce il prossimo avvio.
cd "$(dirname "$0")/.." || exit 1
PATH="$PATH:/c/Program Files/Go/bin"
FINTA=""; DOVE=target; COME=""
for a in "$@"; do case "$a" in finta) FINTA=1;; discord) DOVE=target/discord; COME="--features discord --target-dir target/discord";; *) echo "non capito: $a" >&2; exit 1;; esac; done
mkdir -p "$DOVE/release" target/finta
for x in the-chat thechat-engine thechat thechat-whatsapp; do
  [ -f "$DOVE/release/$x.exe" ] && mv -f "$DOVE/release/$x.exe" "$DOVE/release/$x.prima" 2>/dev/null
done
# negli eseguibili non restano i percorsi di chi costruisce
OPZIONI="target.x86_64-pc-windows-msvc.rustflags=['--remap-path-prefix=$(cygpath -w "$USERPROFILE")=casa', '--remap-path-prefix=$(pwd -W | tr / '\\')=the-chat']"
cargo build --release $COME --config "$OPZIONI" & A=$!
sh whatsapp/costruisci.sh "../$DOVE/release/thechat-whatsapp.exe" -ldflags "-s -w -H=windowsgui" & B=$!
if [ "$FINTA" ]; then wait $B; sh whatsapp/costruisci.sh ../target/finta/wa-finta.exe -tags finta & C=$!; fi
wait $A && [ -f "$DOVE/release/thechat-whatsapp.exe" ] && { [ -z "$C" ] || wait "$C"; } || exit 1
[ "$COME" ] || exit 0

# cio' che entra in Discord: l'incasso (src/incasso-windows) e, se c'e', il tema
D="$DOVE/release/discord"; mkdir -p "$D"
# dentro Discord non c'e' altro: la libreria porta con se' cio' che le serve
cargo build -q --release --manifest-path src/incasso-windows/Cargo.toml --target-dir target/incasso --config "$(echo "$OPZIONI" | sed "s/\[/['-Ctarget-feature=+crt-static', /")" || exit 1
for x in thechat_incasso phoenix; do [ -f "$D/$x.dll" ] && mv -f "$D/$x.dll" "$DOVE/release/$x.prima"; done
cp target/incasso/release/thechat_incasso.dll "$D/" || exit 1
if [ -f target/discord-tema/phoenix.dll ]; then
  cp target/discord-tema/phoenix.dll discord-tema/themes.json discord-tema/LICENSE-EUPL-1.2.txt "$D/" && cp -R discord-tema/themes "$D/" || exit 1
else echo "senza tema: target/discord-tema/phoenix.dll non c'e'"; fi
[ -z "$FINTA" ] || cargo build -q --release --manifest-path prove/finta/discord-windows/Cargo.toml --target-dir target/finta/discord
