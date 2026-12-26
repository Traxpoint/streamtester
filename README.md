# StreamTest

Schnelltest für den [StreamAnalyzer](https://github.com/Traxpoint/streamanalyzer): prüft mit **einer Datei je Standard**, ob das Format erkannt wird und ob dabei etwas abstürzt oder hängt. 70 Testfälle für Broadcast, ProAV, Überwachung und Streaming. Rust, GPL-3.0-or-later, Aufbau nach AV Pilot.

![Ergebnis eines Schnelltests](docs/schnelltest.png)

## Starten

Zuerst bauen (siehe [Bauen](#bauen)), dann:

```bash
docker load -i dist/streamtest-0.1.0.app
docker run -d --name streamtest -p 8080:8080 -v streamtest-data:/data \
  -v "$HOME/Downloads/AV-Testdateien:/testdaten:ro" streamtest:0.1.0
```

`https://localhost:8080` öffnen (selbstsigniertes Zertifikat), mit `admin` / `password` anmelden und ein eigenes Passwort setzen. Dann **Schnelltest starten**.

46 Testdateien sind im Image enthalten. Die übrigen 24 (z. B. ProRes, DNxHD, JPEG 2000, MPEG-H) dürfen nicht ohne Weiteres weitergegeben werden und kommen aus der eingebundenen Sammlung; ohne sie werden diese Fälle übersprungen. Der Container läuft als Benutzer 10001 und braucht Leserecht. Werden Fälle trotz Einbindung übersprungen: `chmod -R a+rX ~/Downloads/AV-Testdateien`.

## Ergebnisse

| Ergebnis | Bedeutung |
|---|---|
| Bestanden | Codec wie erwartet erkannt |
| Abweichung | Datei gelesen, aber Codec unbekannt oder ein anderer |
| Nicht erkannt | StreamAnalyzer meldet einen Fehler |
| Absturz | Prozess durch Signal oder Rust-Panic beendet |
| Zeitüberschreitung | keine Antwort innerhalb von `TEST_TIMEOUT` (30 s) |
| Übersprungen | Testdatei nicht vorhanden |
| Test ungültig | Testdatei verändert (SHA-256) oder StreamAnalyzer nicht startbar |

Geprüft wird die Erkennung (`stream-analyzer probe`), nicht Bildqualität oder vollständige Dekodierung. Varianten desselben Codecs (Dolby Atmos in E-AC-3, DTS-HD MA, HE-AAC, xHE-AAC, HDR-Formate) unterscheidet `probe` nicht; „Bestanden“ heißt dort nur, dass der Grundcodec stimmt.

Ohne Oberfläche, z. B. in der CI (Exit 1 bei Absturz oder Zeitüberschreitung, mit `--strict` bei jeder Abweichung):

```bash
docker run --rm -v "$HOME/Downloads/AV-Testdateien:/testdaten:ro" streamtest:0.1.0 run
```

## NETGEAR Align Controller

Das Image erfüllt die technischen Vorgaben: linux/amd64, Benutzer 10001 ohne Zusatzrechte, schreibgeschütztes Dateisystem (nur `/data`), `/health`, Oberfläche unter `/apps/<name>/`, `align-app.json` mit dem letzten Ergebnis. Mit gesetzter `APP_ID` ist HTTPS in der App aus, das übernimmt der Controller. Angaben für die Einreichung: `app.json`.

Der Controller installiert Apps nur über den **NETGEAR Align AppHub**; die `.app`-Datei ist für Docker-Hosts. Es laufen keine Live-Quellen über den Controller, geöffnet werden nur die Dateien aus dem Testkatalog.

## Bauen

Voraussetzung: Docker mit BuildKit; für die Tests Rust ab 1.85.

```bash
git clone https://github.com/Traxpoint/streamanalyzer ../streamanalyzer
STREAMANALYZER=../streamanalyzer ./build-app.sh   # baut den Prüfling mit, Ergebnis in dist/
cargo test && cargo clippy --all-targets -- -D warnings
```

Eine neue StreamAnalyzer-Version testen: Ordner angeben und neu bauen. Einstellungen: `app.json`. Lizenzen der Testdaten: `LIZENZEN-TESTDATEN.md`.
