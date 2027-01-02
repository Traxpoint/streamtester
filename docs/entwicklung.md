# Entwicklung

[Zurück zur Übersicht](../README.md#dokumentation)

## Bauen

Voraussetzung: Docker mit BuildKit, für die Tests Rust ab 1.85.

```bash
git clone https://github.com/Traxpoint/streamtester && cd streamtester
git clone https://github.com/Traxpoint/streamanalyzer ../streamanalyzer
STREAMANALYZER=../streamanalyzer ./build-app.sh
```

Das baut FFmpeg, den StreamAnalyzer und StreamTest. Ergebnis: `dist/streamtest-<version>.app` und `dist/SHA256SUMS`. Eine andere StreamAnalyzer-Version testen: ihren Ordner in `STREAMANALYZER` angeben und neu bauen.

Danach in beiden Betriebsarten prüfen, als Docker-Container und wie auf dem Align Controller:

```bash
scripts/probestart.sh streamtest:latest
```

**Rust:** Das Image baut mit der Version aus `FROM rust:…` im `Dockerfile`, per Prüfsumme festgelegt; neue Versionen schlägt Dependabot vor. Die Prüfungen auf GitHub nutzen immer das aktuelle Release. Auf dem Rechner selbst muss zum Bauen kein Rust installiert sein.

**FFmpeg anheben:** `FFMPEG_VERSION` (beide Stellen) und `FFMPEG_COMMIT` im `Dockerfile` ändern, dann die [Sollwerte](testdaten.md#neuer-testfall) neu erzeugen. Stimmt der Commit nicht, bricht der Bau ab.

## Prüfen

```bash
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo audit                                   # cargo install cargo-audit --locked
docker run --rm streamtest:latest run         # mitgelieferte Dateien
```

Ohne installiertes Rust, nur mit Docker:

```bash
docker run --rm -v "$PWD:/app" -w /app -e CARGO_TARGET_DIR=/tmp/target rust:1-slim-bookworm \
  sh -c 'rustup component add clippy && cargo clippy --locked --all-targets -- -D warnings && cargo test --locked'
```

Die Unit-Tests prüfen unter anderem Kataloge, Prüfsummen der mitgelieferten Dateien, Bewertung, Anmeldung, Herkunftsprüfung und Pfad-Präfixe.

Ohne Container starten: `cargo run -- serve --analyzer ../streamanalyzer/target/release/stream-analyzer`. Vorsicht: Der Port ist dabei auf allen Netzadressen des Rechners offen.

## GitHub Actions

| Ablauf | Auslöser | Inhalt |
|---|---|---|
| Tests | Push auf `main`, Pull Request, von Hand | Format, Clippy, Unit-Tests; Image bauen, beide Stufen, Probestart mit eingeschränkten Rechten |
| Security | Push auf `main`, Pull Request, montags | `cargo audit` |
| Container | veröffentlichtes Release | Probestart in beiden Betriebsarten, Image nach GHCR; `.app`, Prüfsumme und `…-image.txt` (Referenz und Digest für den Align AppHub) ans Release |

Startet ein Ablauf gar nicht erst, liegt es oft am Ausgabenlimit unter „Billing & plans“, nicht am Code.

## Release

1. Version in `Cargo.toml`, `app.json` (zweimal) und den Beispielen der Dokumentation anheben, `Cargo.lock` aktualisieren, `CHANGELOG.md` ergänzen.
2. Alle Prüfungen oben und beide Stufen mit der Sammlung ausführen.
3. Committen, pushen, auf grüne Abläufe warten.
4. Release mit dem Tag `v<version>` anlegen; Tag und `Cargo.toml` müssen übereinstimmen.

GHCR-Pakete und Releases sind so sichtbar wie dort eingestellt. Vor dem Veröffentlichen: [Hinweise](../SECURITY.md#öffentliches-repository).

## Regeln

* Weitere Regeln, auch für KI-Agenten: [AGENTS.md](../AGENTS.md).
* Keine Passwörter, Schlüssel, Kundendaten, internen Adressen oder vertraulichen Herstellerunterlagen committen. Der Ordner `data/` ist ausgeschlossen.
* Neue Texte der Oberfläche immer auf Deutsch und Englisch in `static/i18n.js`, Adressen immer relativ.
* `auth.rs`, `fsutil.rs`, `sync.rs`, `tls.rs` und `health.rs` stammen aus dem StreamAnalyzer. Sicherheitskorrekturen in beiden Projekten nachziehen.
