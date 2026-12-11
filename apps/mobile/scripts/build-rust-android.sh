#!/bin/sh
# Builds libregia_mobile.so for Android (arm64 phones, x86_64 emulators) into android/app/src/main/jniLibs.
# Runs in Docker (rust image + Android NDK in the `regia-ndk` volume), so it works where native cargo cannot.
# Usage, from the repo root: sh apps/mobile/scripts/build-rust-android.sh [--release]
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
NDK_VERSION=r28c
PROFILE=debug
[ "${1:-}" = "--release" ] && PROFILE=release
docker run --rm -v "$HOST:/src" -v regia-target:/tgt -v regia-cargo:/usr/local/cargo/registry -v regia-ndk:/ndk \
  -e CARGO_TARGET_DIR=/tgt -e CARGO_BUILD_JOBS=2 -e PROFILE=$PROFILE -e NDK_VERSION=$NDK_VERSION -w /src rust:1.98.1 sh -eu -c '
  NDK=/ndk/android-ndk-$NDK_VERSION
  if [ ! -d "$NDK" ]; then
    apt-get -qq update >/dev/null && apt-get -qq install -y unzip >/dev/null
    curl -fsSL -o /ndk/ndk.zip "https://dl.google.com/android/repository/android-ndk-$NDK_VERSION-linux.zip"
    unzip -q /ndk/ndk.zip -d /ndk && rm /ndk/ndk.zip
  fi
  BIN=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android26-clang
  export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=$BIN/x86_64-linux-android26-clang
  export AR=$BIN/llvm-ar
  rustup target add aarch64-linux-android x86_64-linux-android >/dev/null 2>&1
  FLAG=""; [ "$PROFILE" = release ] && FLAG=--release
  for pair in aarch64-linux-android:arm64-v8a x86_64-linux-android:x86_64; do
    target=${pair%%:*}; abi=${pair##*:}
    cargo build -q --locked -p regia-mobile --lib --target "$target" $FLAG
    mkdir -p "apps/mobile/android/app/src/main/jniLibs/$abi"
    cp "/tgt/$target/$PROFILE/libregia_mobile.so" "apps/mobile/android/app/src/main/jniLibs/$abi/"
  done
  ls -l apps/mobile/android/app/src/main/jniLibs/*/
'
