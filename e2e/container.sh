#!/usr/bin/env bash
# Builds the container and checks it, on loopback and on a container network that
# leads nowhere. It needs Docker and curl, and removes what it started.
set -euo pipefail
cd "$(dirname "$0")/.."

name="deco-check-$$"
port="${PORT:-18470}"
password="synthetic access"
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
echo "$password" | compose run --rm -T deco set-password
compose up -d --no-build
id="$(compose ps -q deco)"
healthy "$id"
[ "$(docker top "$id" -eo pid,uid | awk 'END { print $2 }')" = 65532 ] || fail "runs as another user"
curl -s "http://127.0.0.1:$port/" | grep -q '<title>Deco</title>' || fail "no page"
expect 401 -X POST -H 'Content-Type: application/json' -H "Origin: http://127.0.0.1:$port" -d '{}' \
  "http://127.0.0.1:$port/api/current_snapshot"
[ -z "$(curl -s "http://127.0.0.1:$port/health")" ] || fail "the health check tells something"
expect 204 "http://127.0.0.1:$port/health"
SECONDS=0
compose stop
[ "$SECONDS" -lt 6 ] || fail "it took $SECONDS s to stop"
[ "$(docker inspect -f '{{.State.ExitCode}}' "$id")" = 0 ] || fail "a stop looks like a failure"

echo "== another address: only with an access password, and with HTTPS"
docker network create --internal "$name" >/dev/null
docker volume create "$name" >/dev/null
run=(docker run --name "$name" --network "$name" -v "$name:/data" -e "DECO_LISTEN=0.0.0.0:8470"
  --read-only --cap-drop ALL --security-opt no-new-privileges)
"${run[@]}" --rm deco-server && fail "it started without an access password"
echo "$password" | "${run[@]}" --rm -i deco-server set-password
"${run[@]}" -d deco-server >/dev/null
healthy "$name"
address="$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$name")"
expect 200 "https://$address:8470/"
expect 421 -H 'Host: other.example' "https://$address:8470/"
expect 400 "http://$address:8470/"
expect 401 "https://$address:8470/api/snapshots"
sign_in() {
  expect 200 -X POST -H 'Content-Type: application/json' -H "Origin: https://$address:8470" \
    -d "{\"password\":\"$password\"}" "https://$address:8470/api/sign_in"
}
sign_in
certificate() { curl -skv "https://$address:8470/" 2>&1 >/dev/null | grep -i 'expire date'; }
before="$(certificate)"
docker restart "$name" >/dev/null
healthy "$name"
address="$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$name")"
sign_in
[ "$(certificate)" = "$before" ] || fail "the certificate changed with a restart"
docker logs "$name" 2>&1 | grep -q "$password" && fail "the access password is in the log"

echo "The container passed every check."
