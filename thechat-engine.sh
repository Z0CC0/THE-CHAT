#!/bin/sh
# Il motore di THE CHAT, il processo che resta acceso:  thechat-engine
DIR="$(cd "$(dirname "$0")" && pwd)"
EXE="$DIR/target/release/thechat-engine"
[ -x "$EXE" ] || EXE="$EXE.exe"
[ -x "$EXE" ] || { echo "thechat-engine: not built yet: cargo build --release" >&2; exit 1; }
exec "$EXE" "$@"
