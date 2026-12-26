#!/bin/sh
# COSTRUISCE TDLib, la libreria ufficiale di Telegram, dal suo sorgente (github.com/tdlib/td) e la mette
# in tdlib/tdjson.dll. Una volta sola: serve Visual Studio con CMake e vcpkg. Da Git Bash:
#   sh strumenti/tdlib.sh <cartella di lavoro, percorso corto e senza spazi>
# OpenSSL e zlib entrano dentro la dll (x64-windows-static-md): un file solo, nessun'altra dll accanto.
set -e
TD=61f2c63ee8aa0020f00d1d937b3eefb47a466767
VCPKG=84281172fbfc99aa9f24eb48f67009c6a777f228
QUI="$(cd "$(dirname "$0")/.." && pwd)"
LAVORO="$1"; [ -n "$LAVORO" ] || { echo "manca la cartella di lavoro" >&2; exit 1; }
VS="$('/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe' -latest -property installationPath)"
VS="$(cygpath -u "$VS")"
CMAKE="$VS/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin/cmake.exe"
mkdir -p "$LAVORO/dip" && cd "$LAVORO"
printf '{"name":"dip","version":"1.0","builtin-baseline":"%s","dependencies":["openssl","zlib",{"name":"gperf","host":true}]}' "$VCPKG" > dip/vcpkg.json
(cd dip && "$VS/VC/vcpkg/vcpkg.exe" install --triplet x64-windows-static-md --host-triplet x64-windows-static-md)
if [ ! -d td ]; then git init -q td; git -C td fetch -q --depth 1 https://github.com/tdlib/td.git $TD; git -C td checkout -q FETCH_HEAD; fi
DIP="$(cygpath -m "$PWD/dip/vcpkg_installed/x64-windows-static-md")"
GPERF="$(cygpath -m "$(find "$PWD/dip/vcpkg_installed" -name gperf.exe | head -1)")"
"$CMAKE" -S td -B build -A x64 -DCMAKE_PREFIX_PATH="$DIP" -DOPENSSL_ROOT_DIR="$DIP" -DOPENSSL_USE_STATIC_LIBS=ON -DZLIB_INCLUDE_DIR="$DIP/include" -DZLIB_LIBRARY="$DIP/lib/libzs.lib" -DGPERF_EXECUTABLE="$GPERF"
# pochi per volta: i file generati di TDLib chiedono piu' di un giga l'uno
"$CMAKE" --build build --config Release --target tdjson -- -m:1 -p:CL_MPCount=5 -p:UseMultiToolTask=true -v:m
mkdir -p "$QUI/tdlib"
cp build/Release/tdjson.dll td/LICENSE_1_0.txt td/td/generate/scheme/td_api.tl "$QUI/tdlib/"
echo "$TD" > "$QUI/tdlib/commit.txt"
ls -la "$QUI/tdlib"
