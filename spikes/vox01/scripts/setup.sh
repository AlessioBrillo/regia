#!/bin/sh
# One-off setup WITH a network: builds the helper images, downloads models, renders the TTS audio.
# Everything the runner then uses is local. Models and audio go under target/vox01 (not versioned).
# Digests and sha256 of what was fetched are printed so they can be pasted into the results file.
set -eu
export MSYS_NO_PATHCONV=1 # Git Bash would rewrite the container paths below
cd "$(dirname "$0")/../../.."
OUT=target/vox01
HOST="$(pwd -W 2>/dev/null || pwd)"
WHISPER=ghcr.io/ggml-org/whisper.cpp@sha256:3035ceb84e41a5b80466faeb92fc154d3ed2325ccb6b17d1369bf5afbbe68597
mkdir -p "$OUT/models" "$OUT/audio"
docker build -t regia-vox-vosk:1 spikes/vox01/docker/vosk
docker build -t regia-vox-piper:1 spikes/vox01/docker/piper
docker pull "$WHISPER"
# A cut transfer must not leave a file that the next run takes for complete: resume into .part, then rename.
fetch() {
  [ -f "$2" ] && return 0
  curl -fL --no-progress-meter --retry 10 --retry-all-errors --speed-limit 1000 --speed-time 30 -C -     -o "$2.part" "$1"
  mv "$2.part" "$2"
}
for m in base small; do
  fetch "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-$m.bin" "$OUT/models/ggml-$m.bin"
done
for m in vosk-model-small-it-0.22 vosk-model-small-en-us-0.15; do
  [ -d "$OUT/models/$m" ] && continue
  fetch "https://alphacephei.com/vosk/models/$m.zip" "$OUT/$m.zip"
  rm -rf "$OUT/unzip" && unzip -q "$OUT/$m.zip" -d "$OUT/unzip" && mv "$OUT/unzip/$m" "$OUT/models/"
done
docker run --rm -v "$HOST/docs/experiments/vox-01/golden:/in:ro" -v "$HOST/$OUT/audio:/out" regia-vox-piper:1 \
  /in/scripts-v1.jsonl /out
echo "--- record these in the results file ---"
docker image inspect --format '{{.RepoDigests}} {{.Id}}' "$WHISPER" regia-vox-vosk:1 regia-vox-piper:1
sha256sum "$OUT"/models/ggml-*.bin
for d in "$OUT"/models/vosk-model-*; do
  echo "$(cd "$d" && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-64)  $d (tree)"
done
docker run --rm --entrypoint sh regia-vox-piper:1 -c 'sha256sum /voices/*'
