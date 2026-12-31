#!/bin/sh
# Costruisce il ponte: sh whatsapp/costruisci.sh <eseguibile> [opzioni di go build]
# Go riserva 32 MB per la fonte di casualita' della modalita' FIPS, che qui e' spenta: Windows li conta come impegnati.
# La copia sostituita solo in questa costruzione li chiede al primo uso. I numeri casuali sono, come prima, quelli del sistema.
# Se una versione futura di Go cambia quel file, si costruisce lo stesso, coi 32 MB.
cd "$(dirname "$0")" || exit 1
PATH="$PATH:/c/Program Files/Go/bin:/opt/homebrew/bin"
fuori=$1; shift
# macOS da' la memoria solo quando si usa: misurato, i 32 MB li' non pesano e la sostituzione non serve
if [ "$(uname)" = Darwin ]; then exec go build -trimpath "$@" -o "$fuori" .; fi
suo="$(go env GOROOT | tr '\\' '/')/src/crypto/internal/fips140/drbg/entropy_fips140.go"
mkdir -p ../target/go
nostro="$(cd ../target/go && pwd -W)"
sed -e 's/^var memory entropy.ScratchBuffer$/var memory *entropy.ScratchBuffer/' \
    -e 's/^\tvar retries int$/\tif memory == nil {\n\t\tmemory = new(entropy.ScratchBuffer)\n\t}\n&/' -e 's/Seed(&memory)/Seed(memory)/' "$suo" > ../target/go/entropy_fips140.go
if grep -q '^var memory \*entropy' ../target/go/entropy_fips140.go && grep -q 'memory = new' ../target/go/entropy_fips140.go; then
  printf '{"Replace": {"%s": "%s/entropy_fips140.go"}}' "$suo" "$nostro" > ../target/go/sostituti.json
else
  echo "costruisci.sh: Go e' cambiato, il ponte impegnera' 32 MB in piu'" >&2
  echo '{"Replace": {}}' > ../target/go/sostituti.json
fi
go build -overlay "$nostro/sostituti.json" -trimpath "$@" -o "$fuori" .
