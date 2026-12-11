#!/bin/sh
# Builds the release APK of MVP-1 in Docker: the Rust core for arm64 phones and x86_64 emulators, then Flutter.
# .dart_tool lives in a volume so the container never rewrites the native one with its own paths.
# Only those two ABIs are packaged, so a 32-bit device cannot install an app that could not load the core.
# Output: apps/mobile/build/app/outputs/flutter-apk/app-release.apk. Usage, from the repo root:
#   sh apps/mobile/scripts/build-apk.sh
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
sh apps/mobile/scripts/build-rust-android.sh --release
docker run --rm -v "$HOST/apps/mobile:/app" -v regia-gradle:/root/.gradle -v regia-pub:/root/.pub-cache \
  -v regia-dart-tool:/app/.dart_tool -w /app \
  ghcr.io/cirruslabs/flutter:3.41.4 flutter build apk --release --target-platform android-arm64,android-x64
