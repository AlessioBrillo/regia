#!/bin/sh
# Inside the Rust image, from the repository root: libregia_mobile.so for both ABIs, copied into jniLibs.
# Needs PROFILE (debug or release) and NDK_HOME, a directory that keeps the NDK between runs.
set -eu
NDK_VERSION=r28c
# SHA-1 published by Google for android-ndk-r28c-linux.zip (github.com/android/ndk/releases/tag/r28c).
NDK_SHA1=a7b54a5de87fecd125a17d54f73c446199e72a64
NDK=$NDK_HOME/android-ndk-$NDK_VERSION
if [ ! -d "$NDK" ]; then
  apt-get -qq update >/dev/null && apt-get -qq install -y unzip >/dev/null
  curl -fsSL -o $NDK_HOME/ndk.zip "https://dl.google.com/android/repository/android-ndk-$NDK_VERSION-linux.zip"
  echo "$NDK_SHA1  $NDK_HOME/ndk.zip" | sha1sum -c - >/dev/null || { rm -f $NDK_HOME/ndk.zip; echo "NDK checksum mismatch" >&2; exit 1; }
  # Unzip aside and rename: an interrupted run never leaves a half NDK that later runs would trust.
  rm -rf $NDK_HOME/partial && unzip -q $NDK_HOME/ndk.zip -d $NDK_HOME/partial && mv "$NDK_HOME/partial/android-ndk-$NDK_VERSION" "$NDK"
  rm -rf $NDK_HOME/partial $NDK_HOME/ndk.zip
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
  cp "${CARGO_TARGET_DIR:-target}/$target/$PROFILE/libregia_mobile.so" "apps/mobile/android/app/src/main/jniLibs/$abi/"
done
ls -l apps/mobile/android/app/src/main/jniLibs/*/
