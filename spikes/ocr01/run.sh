#!/bin/sh
# Runs OCR-01 in a container: Debian's Tesseract with the Italian tessdata_fast model. `run.sh DIR` keeps the pictures.
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")"
docker run --rm -i -v regia-ocr:/cache python:3.11-slim-bookworm sh -euc '
  apt-get -qq update >/dev/null
  apt-get -qq install -y tesseract-ocr fontconfig fonts-dejavu fonts-liberation fonts-liberation-sans-narrow curl >/dev/null 2>&1
  pip -q install --cache-dir /cache/pip --root-user-action=ignore pillow==12.0.0 numpy==2.3.4 >/dev/null 2>&1
  [ -s /cache/ita.traineddata ] || curl -fsSL -o /cache/ita.traineddata https://github.com/tesseract-ocr/tessdata_fast/raw/4.1.0/ita.traineddata
  tesseract --version | head -1; sha256sum /cache/ita.traineddata
  cat > /tmp/measure.py; python /tmp/measure.py /cache /cache/pictures' < measure.py
