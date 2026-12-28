#!/bin/sh
# Builds the release APK in Docker: the Rust core for arm64 phones and x86_64 emulators, then Flutter.
# .dart_tool lives in a volume so the container never rewrites the native one with its own paths.
# Only those two ABIs are packaged, so a 32-bit device cannot install an app that could not load the core.
# Output: apps/mobile/build/app/outputs/flutter-apk/app-release.apk. Usage, from the repo root:
#   sh apps/mobile/scripts/build-apk.sh
set -eu
export MSYS_NO_PATHCONV=1
cd "$(dirname "$0")/../../.."
HOST="$(pwd -W 2>/dev/null || pwd)"
sh apps/mobile/scripts/fetch-ocr.sh
sh apps/mobile/scripts/build-rust-android.sh --release
# The release key (scripts/make-keystore.sh) is mounted read-only. Without it the APK is debug-signed.
SIGN_DIR="${REGIA_SIGNING_DIR:-$HOME/.regia-signing}"
SIGN_ARGS=""
if [ -f "$SIGN_DIR/key.properties" ]; then
  SIGN_ARGS="-v $(cd "$SIGN_DIR" && (pwd -W 2>/dev/null || pwd)):/signing:ro -e REGIA_SIGNING_DIR=/signing"
else
  echo "WARNING: no release key in $SIGN_DIR: the APK is debug-signed. Run make-keystore.sh before giving it to testers." >&2
fi
# shellcheck disable=SC2086
docker run --rm -v "$HOST/apps/mobile:/app" -v regia-gradle:/root/.gradle -v regia-pub:/root/.pub-cache \
  -v regia-dart-tool:/app/.dart_tool $SIGN_ARGS -w /app \
  ghcr.io/cirruslabs/flutter:3.44.0 flutter build apk --release --target-platform android-arm64,android-x64
