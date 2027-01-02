#!/usr/bin/env bash
# Prüft ein fertiges Image in beiden Betriebsarten: als Docker-Container (HTTPS) und wie auf dem
# NETGEAR Align Controller (HTTP hinter dessen Proxy, Unterpfad, schreibgeschützt, ohne Rechte).
# Aufruf: scripts/probestart.sh <image>      Port: PROBE_PORT (Standard 18080)
set -euo pipefail
image=${1:?Aufruf: probestart.sh <image>}
port=${PROBE_PORT:-18080}
name=streamtest-probe-$$
trap 'docker rm -f "$name" >/dev/null 2>&1 || true' EXIT
fehler() { echo "FEHLER: $*" >&2; docker logs "$name" 2>&1 | tail -20 >&2 || true; exit 1; }
hole() { curl -sk --noproxy '*' "$@"; }

info=$(docker image inspect "$image" --format '{{.Os}}/{{.Architecture}} {{.Config.User}}')
[ "$info" = "linux/amd64 10001:10001" ] || fehler "Image ist '$info', erwartet linux/amd64 und Benutzer 10001"

starte() {
  docker run -d --name "$name" --read-only --cap-drop ALL --security-opt no-new-privileges \
    --memory 512m --pids-limit 512 --tmpfs /data:uid=10001,mode=0700 -p "127.0.0.1:$port:8080" "$@" "$image" >/dev/null
}
pruefe() { # <Name> <Adresse> <Pfad der Oberfläche>
  for _ in $(seq 1 30); do hole -f "$2/health" >/dev/null && break; sleep 1; done
  hole -f "$2/health" >/dev/null || fehler "$1: /health antwortet nicht"
  hole -f "$2$3" | grep -q StreamTest || fehler "$1: Oberfläche unter $3 fehlt"
  [ "$(hole -o /dev/null -w '%{http_code}' "$2/api/tests")" = 401 ] || fehler "$1: Testdaten ohne Anmeldung abrufbar"
  docker exec "$name" /usr/bin/streamtest healthcheck || fehler "$1: Statusprüfung"
  if docker exec "$name" /bin/sh -c true >/dev/null 2>&1; then fehler "$1: Shell im Image"; fi
  docker stop -t 20 "$name" >/dev/null
  code=$(docker inspect -f '{{.State.ExitCode}}' "$name")
  [ "$code" = 0 ] || fehler "$1: beendet sich mit $code"
  docker rm "$name" >/dev/null
  echo "$1: in Ordnung"
}

starte
pruefe "Docker" "https://127.0.0.1:$port" /
starte -e APP_ID=probe -e APP_NAME=streamtest
pruefe "Align Controller" "http://127.0.0.1:$port" /apps/streamtest/
