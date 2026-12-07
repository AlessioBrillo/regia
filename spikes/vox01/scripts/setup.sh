#!/bin/sh
# One-off setup WITH a network: builds the helper images, downloads models, renders the TTS audio.
# Everything the runner then uses is local. Models and audio go under target/vox01 (not versioned).
# Digests and sha256 of what was fetched are printed so they can be pasted into the results file.
set -eu
cd "$(dirname "$0")/../../.."
OUT=target/vox01
mkdir -p "$OUT/models" "$OUT/audio"
docker build -t regia-vox-vosk:1 spikes/vox01/docker/vosk
docker build -t regia-vox-piper:1 spikes/vox01/docker/piper
docker pull ghcr.io/ggml-org/whisper.cpp:main
for m in base small; do
  [ -f "$OUT/models/ggml-$m.bin" ] || curl -fL -o "$OUT/models/ggml-$m.bin" \
    "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-$m.bin"
done
for m in vosk-model-small-it-0.22 vosk-model-small-en-us-0.15; do
  [ -d "$OUT/models/$m" ] || { curl -fL -o "$OUT/$m.zip" "https://alphacephei.com/vosk/models/$m.zip" \
    && (cd "$OUT/models" && unzip -q "../$m.zip"); }
done
docker run --rm -v "$PWD/docs/experiments/vox-01/golden:/in:ro" -v "$PWD/$OUT/audio:/out" regia-vox-piper:1 \
  /in/scripts-v1.jsonl /out
echo "--- record these in the results file ---"
docker image inspect --format '{{.RepoDigests}} {{.Id}}' ghcr.io/ggml-org/whisper.cpp:main regia-vox-vosk:1 regia-vox-piper:1
sha256sum "$OUT"/models/ggml-*.bin
