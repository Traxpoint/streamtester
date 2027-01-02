# StreamTest

Testet den [StreamAnalyzer](https://github.com/Traxpoint/streamanalyzer) mit echten Mediendateien, über eine Weboberfläche oder auf der Kommandozeile. Rust, GPL-3.0-or-later.

* **Stufe 1, Schnelltest:** 70 Dateien, eine je Standard für Broadcast, ProAV, Überwachung und Streaming. Wird das Format erkannt, stürzt etwas ab oder hängt es?
* **Stufe 2, Volltest:** 984 Dateien. Stimmen Auflösung, Bittiefe, Abtastrate, Kanäle und Variante (z. B. HDR10+, Dolby Atmos)? Übersteht er fehlerhafte Dateien?

![Ergebnis eines Volltests](docs/volltest.png)

## Schnellstart

Voraussetzung: Docker auf linux/amd64 und ein gebautes Paket (siehe [Entwicklung](docs/entwicklung.md#bauen)).

```bash
docker load -i dist/streamtest-0.2.3.app
docker run -d --name streamtest --restart unless-stopped \
  --read-only --cap-drop ALL --security-opt no-new-privileges \
  --memory 512m --pids-limit 512 -p 127.0.0.1:8080:8080 \
  -v streamtest-data:/data -v "$PWD/AV-Testdateien:/testdaten:ro" streamtest:0.2.3
```

1. `https://localhost:8080` öffnen. Der Browser warnt, weil das Zertifikat selbstsigniert ist.
2. Mit `admin` / `password` anmelden und sofort ein eigenes Passwort setzen (wird erzwungen).
3. Stufe wählen und **Test starten**.

Die App ist so nur auf dem eigenen Rechner erreichbar. Vor der Freigabe im Netz: [Checkliste](SECURITY.md#checkliste-für-den-betrieb).

Ohne die Sammlung (`-v … /testdaten` weglassen) laufen die 46 mitgelieferten Dateien des Schnelltests; der Rest wird übersprungen.

## Dokumentation

| Dokument | Inhalt |
|---|---|
| [Bedienung](docs/bedienung.md) | Oberfläche, Ergebnisse, CSV, Kommandozeile |
| [Betrieb](docs/betrieb.md) | Einstellungen, Update, Sicherung, Passwort zurücksetzen, Reverse Proxy, Align Controller, Fehlersuche |
| [Sicherheit](SECURITY.md) | Lücken melden, Schutzmaßnahmen, bekannte Grenzen, Checkliste |
| [API](docs/api.md) | HTTP-Schnittstelle mit Beispielen |
| [Architektur](docs/architektur.md) | Aufbau, Ablauf eines Tests, Bewertung, gespeicherte Daten |
| [Testdaten](docs/testdaten.md) | Sammlung, Lizenzstatus, Sollwerte, neue Testfälle |
| [Entwicklung](docs/entwicklung.md) | Bauen, prüfen, CI, Release |
| [Befunde](docs/befunde.md) | gefundene Fehler im StreamAnalyzer und Stand der Korrekturen |

Außerdem: [Änderungen](CHANGELOG.md), [Lizenzen der Testdaten](LIZENZEN-TESTDATEN.md), [offene Sollwerte](docs/sollwerte-offen.md), [Regeln für KI-Agenten](AGENTS.md).

## Grenzen

* Geprüft wird, was der StreamAnalyzer über eine Datei meldet. Bildqualität und vollständige Dekodierung prüft keine der Stufen.
* Live-Quellen, Netzwerkmitschnitte (PCAP) und Untertitel sind nicht enthalten.
* Auf einem echten NETGEAR Align Controller ist StreamTest noch nicht getestet.

## Lizenz

StreamTest steht unter [GPL-3.0-or-later](LICENSE). Das Image enthält FFmpeg 9.1 (LGPL-2.1+, unverändert aus dem [Quelltext](https://github.com/FFmpeg/FFmpeg/tree/n9.1) gebaut) und dav1d. Für Testdateien gelten eigene Lizenzen, siehe [Testdaten](docs/testdaten.md#lizenzstatus).
