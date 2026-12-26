#!/usr/bin/env bash
# Baut das Image (linux/amd64) und packt es als dist/streamtest-<version>.app (wie AV Pilot):
# gzip-komprimiertes `docker save`, auf Docker-Hosts mit `docker load -i <datei>` laden.
# Der Align Controller installiert nur Pakete aus dem NETGEAR Align AppHub, nicht diese Datei.
#
# STREAMANALYZER=<ordner>  Projektordner des Prüflings (Standard: ../streamanalyzer)
# Weitere Argumente gehen an `docker build`.
set -euo pipefail
cd "$(dirname "$0")"
SA=${STREAMANALYZER:-../streamanalyzer}
[ -f "$SA/Cargo.toml" ] || { echo "StreamAnalyzer nicht gefunden: $SA (STREAMANALYZER setzen)" >&2; exit 1; }
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
mkdir -p dist
docker build --platform linux/amd64 --build-arg VERSION="$VERSION" --build-context streamanalyzer="$SA" \
  --provenance=false --sbom=false -t "streamtest:$VERSION" -t streamtest:latest "$@" .
docker save "streamtest:$VERSION" streamtest:latest | gzip -9 > "dist/streamtest-$VERSION.app"
(cd dist && sha256sum "streamtest-$VERSION.app" > SHA256SUMS)
echo "Fertig: dist/streamtest-$VERSION.app ($(du -h "dist/streamtest-$VERSION.app" | cut -f1))"
