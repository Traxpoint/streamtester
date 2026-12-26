# StreamTest

Testet den [StreamAnalyzer](https://github.com/Traxpoint/streamanalyzer) in zwei Stufen, mit Weboberfläche oder auf der Kommandozeile:

* **Stufe 1, Schnelltest:** 70 Dateien, eine je Standard für Broadcast, ProAV, Überwachung und Streaming. Wird das Format erkannt, stürzt etwas ab oder hängt es?
* **Stufe 2, Volltest:** 983 Dateien. Stimmen Auflösung, Bittiefe, Abtastrate, Kanäle und Variante (z. B. HDR10+, Dolby Atmos)? Übersteht er fehlerhafte Dateien?

 Rust, GPL-3.0-or-later, Aufbau nach AV Pilot.

![Ergebnis eines Volltests](docs/volltest.png)

## Starten

Zuerst bauen (siehe [Bauen](#bauen)), dann:

```bash
docker load -i dist/streamtest-0.2.0.app
docker run -d --name streamtest -p 8080:8080 -v streamtest-data:/data \
  -v "$HOME/Downloads/AV-Testdateien:/testdaten:ro" streamtest:0.2.0
```

`https://localhost:8080` öffnen (selbstsigniertes Zertifikat), mit `admin` / `password` anmelden und ein eigenes Passwort setzen. Dann Stufe wählen und **Test starten**.

47 Testdateien des Schnelltests sind im Image enthalten. Alle anderen (z. B. ProRes, DNxHD, JPEG 2000, MPEG-H, die ISO-Konformitätsdateien) dürfen nicht ohne Weiteres weitergegeben werden und kommen aus der eingebundenen Sammlung; ohne sie werden diese Fälle übersprungen. Der Container läuft als Benutzer 10001 und braucht Leserecht. Werden Fälle trotz Einbindung übersprungen oder als nicht lesbar gemeldet: `chmod -R a+rX ~/Downloads/AV-Testdateien`.

## Ergebnisse

| Ergebnis | Bedeutung |
|---|---|
| Bestanden | Codec wie erwartet erkannt |
| Abweichung | Datei gelesen, aber Codec unbekannt oder ein anderer |
| Unvollständig | alles Gemeldete stimmt, aber verlangte Angaben (z. B. Bittiefe, HDR-Art) fehlen |
| Nicht erkannt | StreamAnalyzer meldet einen Fehler |
| Absturz | Prozess durch Signal oder Rust-Panic beendet |
| Zeitüberschreitung | keine Antwort innerhalb von `TEST_TIMEOUT` (30 s) |
| Übersprungen | Testdatei nicht vorhanden |
| Test ungültig | Testdatei nicht lesbar oder verändert (SHA-256), oder StreamAnalyzer nicht startbar |

Stufe 1 prüft nur den Codec. „Bestanden“ heißt bei Dolby Atmos oder HDR10+ dort nur, dass der Grundcodec stimmt; die Variante prüft Stufe 2. Bildqualität und vollständige Dekodierung prüft keine der Stufen.

### Stufe 2

* **Sollwerte** stammen aus FFmpeg 9.1 und MediaInfo. Widersprechen sie sich, wird der Wert nicht geprüft; die Liste steht in [docs/sollwerte-offen.md](docs/sollwerte-offen.md). Bei 273 Dateien ist mindestens ein Wert nur durch FFmpeg belegt. Dort sind gemeinsame Fehler von FFmpeg und StreamAnalyzer nicht erkennbar.
* **Robustheit:** 171 fehlerhafte, verschlüsselte oder seltene Dateien laufen durch `probe` und `analyze`. Eine saubere Fehlermeldung gilt als bestanden.
* **Bittiefe** kommt aus dem Feld `bit_depth`, sonst aus der WebCodecs-Kennung. **Varianten** kommen aus `variant` oder `hdr`. Meldet der StreamAnalyzer diese Felder künftig, werden sie ohne Änderung hier geprüft.
* Netzwerkmitschnitte (PCAP), Untertitel und kopflose G.7xx-Rohdaten der Sammlung sind nicht enthalten.


Ohne Oberfläche, z. B. in der CI (Exit 1 bei Absturz oder Zeitüberschreitung, mit `--strict` bei jeder Abweichung):

```bash
docker run --rm -v "$HOME/Downloads/AV-Testdateien:/testdaten:ro" streamtest:0.2.0 run --stufe 2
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

Eine neue StreamAnalyzer-Version testen: Ordner angeben und neu bauen. Einstellungen: `app.json`. Lizenzen der Testdaten: `LIZENZEN-TESTDATEN.md`. FFmpeg wird im Image unverändert aus dem [Quelltext](https://github.com/FFmpeg/FFmpeg/tree/n9.1) gebaut (LGPL-2.1+).

Sollwerte neu erzeugen: `scripts/sollwerte.py <AV-Testdateien> [ffprobe]` (braucht `mediainfo`).
