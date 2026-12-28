#!/bin/sh
# Measures the store on the connected phone (ADR-002: a change under 50 ms at p95 with 5000 notes). It runs a program of
# its own on made-up notes in /data/local/tmp and removes them: the app and its notes are not touched.
# Usage, from anywhere, with one phone in `adb devices`: sh apps/mobile/scripts/bench-phone.sh
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
OUT=apps/mobile/build/store_bench
mkdir -p "$(dirname "$OUT")"
docker run --rm -v "$HOST:/src" -v regia-target:/tgt -v regia-cargo:/usr/local/cargo/registry -v regia-ndk:/ndk \
  -e CARGO_TARGET_DIR=/tgt -e CARGO_BUILD_JOBS=2 -w /src rust:1.98.1 sh -eu -c '
  BIN=$(ls -d /ndk/android-ndk-*/toolchains/llvm/prebuilt/linux-x86_64/bin | head -1)
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android26-clang AR=$BIN/llvm-ar
  export CC_aarch64_linux_android=$CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER
  rustup target add aarch64-linux-android >/dev/null 2>&1
  cargo build -q --locked --release -p regia-app --example store_bench --target aarch64-linux-android
  cp /tgt/aarch64-linux-android/release/examples/store_bench '"$OUT"
adb push "$OUT" /data/local/tmp/store_bench >/dev/null
adb shell 'chmod 755 /data/local/tmp/store_bench; rm -rf /data/local/tmp/bench
  /data/local/tmp/store_bench /data/local/tmp/bench; rm -rf /data/local/tmp/bench /data/local/tmp/store_bench'
