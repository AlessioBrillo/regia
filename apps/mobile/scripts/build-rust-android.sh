#!/bin/sh
# Builds libregia_mobile.so for Android (arm64 phones, x86_64 emulators) into android/app/src/main/jniLibs.
# Runs in Docker (rust image + Android NDK in the `regia-ndk` volume), so it works where native cargo cannot.
# What runs inside is rust-android-in-container.sh, which the CI gate runs too.
# Usage, from the repo root: sh apps/mobile/scripts/build-rust-android.sh [--release]
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
PROFILE=debug
[ "${1:-}" = "--release" ] && PROFILE=release
docker run --rm -v "$HOST:/src" -v regia-target:/tgt -v regia-cargo:/usr/local/cargo/registry -v regia-ndk:/ndk \
  -e CARGO_TARGET_DIR=/tgt -e CARGO_BUILD_JOBS=2 -e PROFILE=$PROFILE -e NDK_HOME=/ndk -w /src rust:1.98.1 \
  sh apps/mobile/scripts/rust-android-in-container.sh
