#!/bin/sh
# THE CHAT from the command line, without a window:  thechat commands
DIR="$(cd "$(dirname "$0")" && pwd)"
EXE="$DIR/target/release/thechat"
[ -x "$EXE" ] || EXE="$EXE.exe"
[ -x "$EXE" ] || { echo "thechat: not built yet: cargo build --release" >&2; exit 1; }
exec "$EXE" "$@"
