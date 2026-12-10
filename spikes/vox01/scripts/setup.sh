#!/bin/sh
# One-off setup WITH a network: builds the helper images, downloads models, renders the TTS audio.
# Everything the runner then uses is local. Models and audio go under target/vox01 (not versioned).
# Models are checked against the sha256 published in docs/experiments/vox-01/results-increment-1.md: a mismatch aborts.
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
# A fixed commit, not `main`: the file behind a moving ref can change under the same name.
HF=https://huggingface.co/ggerganov/whisper.cpp/resolve/5359861c739e955e79d9a303bcbc70fb988958b1
tree_sha() { (cd "$1" && find . -type f -print0 | sort -z | xargs -0 sha256sum | sha256sum | cut -c1-64); }
check() {
  [ "$1" = "$2" ] && return 0
  echo "sha256 mismatch for $3: got $1, expected $2. Delete it and rerun." >&2
  exit 1
}
for m in base:60ed5bc3dd14eea856493d334349b405782ddcaf0028d4b5df4088345fba2efe \
  small:1be3a9b2063867b937e64e2ec7483364a79917e157fa98c5d94b5c1fffea987b; do
  f="$OUT/models/ggml-${m%%:*}.bin"
  fetch "$HF/ggml-${m%%:*}.bin" "$f"
  check "$(sha256sum "$f" | cut -c1-64)" "${m#*:}" "$f"
done
for m in vosk-model-small-it-0.22:8b6ee45265f99dfbc9e5831492325cd3be11b5e5bf892a0b7915bd2feabec3c5 \
  vosk-model-small-en-us-0.15:28a7fe5831ccb61ee31a8692a5576add58440cbb65195f7105e1cdf26f433a86; do
  d="$OUT/models/${m%%:*}"
  if [ ! -d "$d" ]; then
    fetch "https://alphacephei.com/vosk/models/${m%%:*}.zip" "$OUT/${m%%:*}.zip"
    rm -rf "$OUT/unzip" && unzip -q "$OUT/${m%%:*}.zip" -d "$OUT/unzip" && mv "$OUT/unzip/${m%%:*}" "$OUT/models/"
  fi
  check "$(tree_sha "$d")" "${m#*:}" "$d"
done
docker run --rm -v "$HOST/docs/experiments/vox-01/golden:/in:ro" -v "$HOST/$OUT/audio:/out" regia-vox-piper:1 \
  /in/scripts-v1.jsonl /out
echo "models verified; image digests and voices, for the results file:"
docker image inspect --format '{{.RepoDigests}} {{.Id}}' "$WHISPER" regia-vox-vosk:1 regia-vox-piper:1
docker run --rm --entrypoint sh regia-vox-piper:1 -c 'sha256sum /voices/*'
