#!/bin/sh
# Deploy or update the family relay on this box (HT-12): sh backend/relay/deploy.sh
# Listens on 127.0.0.1 only; TLS is the reverse proxy's job (Caddyfile.example).
set -eu
cd "$(dirname "$0")/../.."
key_file="${REGIA_KEY_FILE:-$HOME/.regia-relay-key}"
port="${REGIA_PORT:-8787}"

[ -s "$key_file" ] || (umask 077 && openssl rand -base64 32 >"$key_file")
docker build -f backend/relay/Dockerfile -t "regia-relay:$(git rev-parse --short HEAD)" -t regia-relay:latest .
docker rm -f regia-relay >/dev/null 2>&1 || true
# Passed by name, so the key never shows up in the process list.
REGIA_RELAY_CREATE_KEY="$(cat "$key_file")" docker run -d --name regia-relay --restart unless-stopped \
  -p "127.0.0.1:$port:8787" -v regia-relay:/data -e REGIA_RELAY_CREATE_KEY regia-relay:latest >/dev/null

# 200: the database answers and the last daily copy, if there was one, worked.
i=0
until [ "$(curl -s -o /dev/null -w '%{http_code}' "http://127.0.0.1:$port/health")" = 200 ]; do
  i=$((i + 1))
  if [ "$i" -ge 15 ]; then
    docker logs regia-relay >&2
    echo "the relay does not answer on 127.0.0.1:$port" >&2
    exit 1
  fi
  sleep 1
done
echo "OK: relay on 127.0.0.1:$port, creation key in $key_file (keep it in a password manager)"
