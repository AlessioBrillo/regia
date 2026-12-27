#!/bin/sh
# Fetches what reads a photo on the phone: Tesseract4Android (Apache-2.0) and the Italian model (Apache-2.0).
# Both are pinned by SHA-256; nothing is kept that does not match. Usage, from anywhere: sh apps/mobile/scripts/fetch-ocr.sh
set -eu
cd "$(dirname "$0")/../android/app"
get() {
  if [ ! -f "$1" ]; then
    mkdir -p "$(dirname "$1")"
    curl -fsSL -o "$1.part" "$3"
    echo "$2  $1.part" | sha256sum -c - >/dev/null || { rm -f "$1.part"; echo "checksum mismatch: $3" >&2; exit 1; }
    mv "$1.part" "$1"
  fi
}
get libs/tesseract4android-4.9.0.aar bce5d6413a1a5ae3d7240033fbbc851ba3217d0a08d9769400e17a077f42cb2a \
  https://jitpack.io/cz/adaptech/tesseract4android/tesseract4android/4.9.0/tesseract4android-4.9.0.aar
get src/main/assets/ita.traineddata b8f89e1e785118dac4d51ae042c029a64edb5c3ee42ef73027a6d412748d8827 \
  https://github.com/tesseract-ocr/tessdata_fast/raw/4.1.0/ita.traineddata
