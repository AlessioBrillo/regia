#!/bin/sh
# Builds libregia_mobile.so for Android (arm64 phones, x86_64 emulators) into android/app/src/main/jniLibs.
# Runs in Docker (rust image + Android NDK in the `regia-ndk` volume), so it works where native cargo cannot.
# Usage, from the repo root: sh apps/mobile/scripts/build-rust-android.sh [--release]
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
NDK_VERSION=r28c
# SHA-1 published by Google for android-ndk-r28c-linux.zip (github.com/android/ndk/releases/tag/r28c).
NDK_SHA1=a7b54a5de87fecd125a17d54f73c446199e72a64
PROFILE=debug
[ "${1:-}" = "--release" ] && PROFILE=release
docker run --rm -v "$HOST:/src" -v regia-target:/tgt -v regia-cargo:/usr/local/cargo/registry -v regia-ndk:/ndk \
  -e CARGO_TARGET_DIR=/tgt -e CARGO_BUILD_JOBS=2 -e PROFILE=$PROFILE -e NDK_VERSION=$NDK_VERSION -e NDK_SHA1=$NDK_SHA1 -w /src rust:1.98.1 sh -eu -c '
  NDK=/ndk/android-ndk-$NDK_VERSION
  if [ ! -d "$NDK" ]; then
    apt-get -qq update >/dev/null && apt-get -qq install -y unzip >/dev/null
    curl -fsSL -o /ndk/ndk.zip "https://dl.google.com/android/repository/android-ndk-$NDK_VERSION-linux.zip"
    echo "$NDK_SHA1  /ndk/ndk.zip" | sha1sum -c - >/dev/null || { rm -f /ndk/ndk.zip; echo "NDK checksum mismatch" >&2; exit 1; }
    # Unzip aside and rename: an interrupted run never leaves a half NDK that later runs would trust.
    rm -rf /ndk/partial && unzip -q /ndk/ndk.zip -d /ndk/partial && mv "/ndk/partial/android-ndk-$NDK_VERSION" "$NDK"
    rm -rf /ndk/partial /ndk/ndk.zip
  fi
  BIN=$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=$BIN/aarch64-linux-android26-clang
  export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=$BIN/x86_64-linux-android26-clang
  export AR=$BIN/llvm-ar
  # C sources (ring, under TLS) are compiled by cc-rs, which looks for compilers by another name.
  export CC_aarch64_linux_android=$BIN/aarch64-linux-android26-clang
  export CC_x86_64_linux_android=$BIN/x86_64-linux-android26-clang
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
