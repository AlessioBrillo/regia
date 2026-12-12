#!/bin/sh
# Creates the release signing key ONCE, outside the repository, for the APK you give to testers.
# Usage: sh apps/mobile/scripts/make-keystore.sh      (Docker running; folder: $REGIA_SIGNING_DIR or ~/.regia-signing)
# Back the folder up: with a different key, testers cannot install an update over the version they have, and a lost
# key cannot be recovered. Never commit it or share it (it is in .gitignore anyway).
set -eu
export MSYS_NO_PATHCONV=1
DIR="${REGIA_SIGNING_DIR:-$HOME/.regia-signing}"
if [ -e "$DIR/release.jks" ] || [ -e "$DIR/key.properties" ]; then
  echo "A signing key already exists in $DIR: not overwriting it." >&2
  exit 1
fi
mkdir -p "$DIR"
HOSTDIR="$(cd "$DIR" && (pwd -W 2>/dev/null || pwd))"
docker run --rm -v "$HOSTDIR:/signing" ghcr.io/cirruslabs/flutter:3.41.4 sh -c '
  set -eu
  PASS="$(head -c 24 /dev/urandom | base64 | tr -d "/+=" | head -c 24)"
  keytool -genkeypair -v -keystore /signing/release.jks -storetype PKCS12 -alias regia -keyalg RSA -keysize 4096 \
    -validity 10000 -storepass "$PASS" -keypass "$PASS" -dname "CN=Regia" >/dev/null
  printf "storeFile=release.jks\nkeyAlias=regia\nstorePassword=%s\nkeyPassword=%s\n" "$PASS" "$PASS" > /signing/key.properties
'
echo "Created $DIR/release.jks and key.properties. Back this folder up now."
