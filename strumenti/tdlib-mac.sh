#!/bin/sh
# COSTRUISCE TDLib per macOS, lo stesso commit di Windows (`strumenti/tdlib.sh`), e la mette in tdlib/libtdjson.dylib.
# Una volta sola: serve Xcode, e `brew install cmake openssl@3`.   sh strumenti/tdlib-mac.sh <cartella di lavoro>
# OpenSSL entra dentro la libreria; zlib e C++ sono quelli di macOS: niente dipende da Homebrew.
set -e
QUI="$(cd "$(dirname "$0")/.." && pwd)"
TD="$(sed -n 's/^TD=//p' "$QUI/strumenti/tdlib.sh")"
LAVORO="$1"; [ -n "$LAVORO" ] || { echo "manca la cartella di lavoro" >&2; exit 1; }
export PATH="$PATH:/opt/homebrew/bin" DEVELOPER_DIR="${DEVELOPER_DIR:-/Applications/Xcode.app/Contents/Developer}" MACOSX_DEPLOYMENT_TARGET=15.0
mkdir -p "$LAVORO" && LAVORO="$(cd "$LAVORO" && pwd -P)" && cd "$LAVORO"
if [ ! -d td ]; then git init -q td; git -C td fetch -q --depth 1 https://github.com/tdlib/td.git "$TD"; git -C td checkout -q FETCH_HEAD; fi
[ "$(git -C td rev-parse HEAD)" = "$TD" ] || { echo "$LAVORO/td non e' al commit $TD" >&2; exit 1; }
# nella libreria non resta il percorso di chi la costruisce
SENZA="-ffile-prefix-map=$LAVORO=build"
cmake -S td -B build -DCMAKE_BUILD_TYPE=Release -DOPENSSL_ROOT_DIR="$(brew --prefix openssl@3)" -DOPENSSL_USE_STATIC_LIBS=ON \
  -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_C_FLAGS="$SENZA" -DCMAKE_CXX_FLAGS="$SENZA" -DCMAKE_SHARED_LINKER_FLAGS=-Wl,-dead_strip
# pochi per volta: i file generati di TDLib chiedono piu' di un giga l'uno
cmake --build build --target tdjson -j "${LAVORI:-4}"
mkdir -p "$QUI/tdlib"
strip -x -o "$QUI/tdlib/libtdjson.dylib" "$(find "$LAVORO/build" -name 'libtdjson.*.dylib' -type f | head -1)"
install_name_tool -id @rpath/libtdjson.dylib "$QUI/tdlib/libtdjson.dylib" 2>/dev/null
codesign --force --sign - "$QUI/tdlib/libtdjson.dylib"
cp td/LICENSE_1_0.txt td/td/generate/scheme/td_api.tl "$QUI/tdlib/"
echo "$TD" > "$QUI/tdlib/commit.txt"
if otool -L "$QUI/tdlib/libtdjson.dylib" | grep -E '/opt/|/usr/local/'; then echo "la libreria dipende da Homebrew" >&2; exit 1; fi
ls -la "$QUI/tdlib"
