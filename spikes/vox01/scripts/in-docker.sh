#!/bin/sh
# For machines where native cargo cannot run (or is not installed): the runner and the capture run in a container.
# Usage, after scripts/setup.sh:
#   in-docker.sh note FILE.wav it|en [runtime]   transcribe one voice note (default vosk:small) and capture it
#   in-docker.sh bench runtime clean|noisy [...]  one VOX-01 configuration, RAW in target/vox01
#   in-docker.sh extract                         propose a due date for each captured note, a person confirms it
#   in-docker.sh cargo ...                       any cargo command (review, query, act, verify)
# The container gets the Docker socket to start the transcription containers: that is full control of the local
# Docker daemon, acceptable only for this throwaway spike on your own machine.
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
# The volume is mounted at its own daemon-side path, so the `-v` paths the runner passes to Docker resolve.
VOL=regia-vox
MNT=/var/lib/docker/volumes/$VOL/_data
CIRCLE=01a21ee0-d408-7000-8000-000000000001 # DEMO_CIRCLE of the justfile

printf 'FROM rust:1.98.1\nCOPY --from=docker:cli /usr/local/bin/docker /usr/local/bin/docker\n' \
  | docker build -q -t regia-vox-runner:1 - >/dev/null

in_container() {
  tty=""
  [ -t 0 ] && tty="-t"
  docker run --rm -i $tty -v "$HOST:/src" -v "$VOL:$MNT" -v regia-target:/tgt \
    -v regia-cargo:/usr/local/cargo/registry -v regia-rustup:/usr/local/rustup -v /var/run/docker.sock:/var/run/docker.sock \
    -e CARGO_TARGET_DIR=/tgt -w /src regia-vox-runner:1 "$@"
}
runner() {
  in_container cargo run -q --locked -p regia-spike-vox01 --release --example run -- --models-dir "$MNT/models" "$@"
}
sync_inputs() {
  in_container sh -c "mkdir -p $MNT/adhoc && cp -ru target/vox01/models target/vox01/audio $MNT/"
}

mode="${1:?note, extract, bench or cargo}"
shift
case "$mode" in
  note)
    wav="${1:?wav file}"
    lang="${2:?it or en}"
    stem="$(basename "$wav" .wav)"
    # The name reaches `sh -c` lines below and in the runner: letters, digits, dot, dash and underscore only.
    case "$stem" in
      "" | *[!A-Za-z0-9._-]*)
        echo "rename the file: only letters, digits, '.', '_' and '-' are accepted (got '$stem')" >&2
        exit 2
        ;;
    esac
    sync_inputs
    # A voice recording must not stay behind in the volume, also when the transcription fails or is refused.
    trap 'docker run --rm -v "$VOL:$MNT" rust:1.98.1 rm -f "$MNT/adhoc/$stem.wav"' EXIT
    docker run --rm -i -v "$VOL:$MNT" rust:1.98.1 sh -c "cat > '$MNT/adhoc/$stem.wav'" < "$wav"
    runner --runtime "${3:-vosk:small}" --wav "$MNT/adhoc/$stem.wav" --lang "$lang" --transcripts-dir target/voice
    in_container sh -c "cargo run -q --locked -p regia-domain --features synthetic \
      --example capture -- --transcript 'target/voice/$stem.json' --store target/demo-store.jsonl --circle $CIRCLE"
    ;;
  bench)
    rt="${1:?runtime}"
    cond="${2:?clean or noisy}"
    shift 2
    sync_inputs
    name="$(echo "$rt" | tr ':' '-')-$cond"
    runner --runtime "$rt" --cond "$cond" --audio-dir "$MNT/audio" --out "target/vox01/raw-$name.jsonl" "$@"
    ;;
  extract)
    # The container clock is UTC: pass the host's offset, so "domani alle dieci" is ten o'clock here.
    in_container cargo run -q --locked -p regia-spike-ai01 --example extract -- \
      --store target/demo-store.jsonl --circle "$CIRCLE" --utc-offset "$(date +%:z)" "$@"
    ;;
  cargo) in_container cargo "$@" ;;
  *)
    echo "unknown mode: $mode" >&2
    exit 2
    ;;
esac
