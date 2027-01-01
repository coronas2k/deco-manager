#!/usr/bin/env bash
# Builds the container and checks it, on loopback and on a container network that
# leads nowhere. It needs Docker and curl, and removes what it started.
set -euo pipefail
cd "$(dirname "$0")/.."

name="deco-check-$$"
port="${PORT:-18470}"
export DECO_LISTEN="127.0.0.1:$port"

compose() { docker compose -p "$name" "$@"; }
fail() {
  echo "FAILED: $*" >&2
  exit 1
}
clean() {
  docker rm -f "$name" >/dev/null 2>&1 || true
  compose down --volumes >/dev/null 2>&1 || true
  docker volume rm "$name" >/dev/null 2>&1 || true
  docker network rm "$name" >/dev/null 2>&1 || true
}
trap clean EXIT

healthy() {
  for _ in $(seq 60); do
    [ "$(docker inspect -f '{{.State.Health.Status}}' "$1")" = healthy ] && return
    sleep 1
  done
  docker logs "$1" >&2
  fail "the container is not healthy"
}
status() { curl -sk -o /dev/null -w '%{http_code}' "$@" || true; }
expect() {
  local want="$1" got
  shift
  got="$(status "$@")"
  [ "$got" = "$want" ] || fail "$* answered $got, not $want"
}

docker build -t deco-server .

echo "== compose.yaml, on this computer only"
compose up -d --no-build
id="$(compose ps -q deco)"
healthy "$id"
[ "$(docker top "$id" -eo pid,uid | awk 'END { print $2 }')" = 65532 ] || fail "runs as another user"
curl -s "http://127.0.0.1:$port/" | grep -q '<title>Deco</title>' || fail "no page"
ask() { # <origin> <address> <want>
  local origin=()
  [ -z "$1" ] || origin=(-H "Origin: $1")
  expect "$3" -X POST -H 'Content-Type: application/json' "${origin[@]}" -d '{}' "$2/api/current_snapshot"
}
page="http://127.0.0.1:$port"
ask "$page" "$page" 200
ask "http://other.example" "$page" 403
ask "" "$page" 403
expect 403 "$page/api/snapshots"
compose logs deco 2>&1 | grep -q 'everyone on this network' && fail "a warning about the network on loopback"
[ -z "$(curl -s "http://127.0.0.1:$port/health")" ] || fail "the health check tells something"
expect 204 "http://127.0.0.1:$port/health"
SECONDS=0
compose stop
[ "$SECONDS" -lt 6 ] || fail "it took $SECONDS s to stop"
[ "$(docker inspect -f '{{.State.ExitCode}}' "$id")" = 0 ] || fail "a stop looks like a failure"

echo "== another address: with HTTPS only, and with a line about it in the log"
docker network create --internal "$name" >/dev/null
docker volume create "$name" >/dev/null
run=(docker run --name "$name" --network "$name" -v "$name:/data" -e "DECO_LISTEN=0.0.0.0:8470"
  --read-only --cap-drop ALL --security-opt no-new-privileges)
"${run[@]}" -d deco-server >/dev/null
healthy "$name"
address="$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$name")"
expect 200 "https://$address:8470/"
expect 421 -H 'Host: other.example' "https://$address:8470/"
expect 400 "http://$address:8470/"
expect 403 "https://$address:8470/api/snapshots"
ask "https://$address:8470" "https://$address:8470" 200
ask "https://other.example" "https://$address:8470" 403
docker logs "$name" 2>&1 | grep -q 'everyone on this network' || fail "no line about who can open it"
certificate() { curl -skv "https://$address:8470/" 2>&1 >/dev/null | grep -i 'expire date'; }
before="$(certificate)"
docker restart "$name" >/dev/null
healthy "$name"
address="$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$name")"
ask "https://$address:8470" "https://$address:8470" 200
[ "$(certificate)" = "$before" ] || fail "the certificate changed with a restart"

echo "The container passed every check."
