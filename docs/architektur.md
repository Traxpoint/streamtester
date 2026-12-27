# Architektur

[Zurück zur Übersicht](../README.md#dokumentation)

```mermaid
flowchart LR
  B[Browser] -->|HTTPS, Anmeldung| S[StreamTest]
  K[Kommandozeile] --> S
  T[(Testdateien, nur lesend)] -->|SHA-256 prüfen| S
  S -->|je Testfall ein Prozess| A[stream-analyzer]
  T --> A
  A -->|JSON| S
  S --> D[(/data: Läufe, Benutzer, TLS)]
```

## Module

| Datei | Aufgabe |
|---|---|
| `src/main.rs` | Kommandozeile und Einstellungen |
| `src/runner.rs` | Testkataloge, Start des Prüflings, Bewertung, Läufe, CSV |
| `src/server.rs` | HTTP, Zugriffsschutz, Sicherheitskopfzeilen |
| `src/auth.rs` | Benutzer, Passwörter, Sitzungen, Login-Bremse |
| `src/apphub.rs` | Pfad-Präfix, Betrieb als App auf dem Align Controller |
| `src/tls.rs`, `src/health.rs` | Zertifikat, Statusprüfung |
| `src/fsutil.rs`, `src/sync.rs` | sicheres Schreiben, Sperren |
| `static/` | Oberfläche ohne Framework, im Programm eingebettet |
| `tests/*.json` | Testkataloge, im Programm eingebettet |

## Ablauf eines Testfalls

1. Datei in `/testdaten`, dann unter den mitgelieferten suchen. Fehlt sie: „Übersprungen“.
2. SHA-256 mit dem Katalog vergleichen. Passt sie nicht: „Test ungültig“.
3. `stream-analyzer probe <datei>` als eigenen Prozess starten: leere Umgebung, höchstens 2 GiB Adressraum, keine Core-Dumps, `TEST_TIMEOUT`, höchstens 1 MiB Ausgabe.
4. Ende des Prozesses werten: Signal oder Panic ist „Absturz“, keine Antwort „Zeitüberschreitung“, anderer Fehler „Nicht erkannt“.
5. JSON mit den Sollwerten vergleichen. Robustheitsfälle durchlaufen zusätzlich `analyze --seconds 2`.

## Erwartete Ausgabe des Prüflings

`streams[]` mit `kind`, `codec`, `width`, `height`, `sample_rate`, `channels` und `webcodec`. Optional und bisher vom StreamAnalyzer nicht geliefert:

| Feld | Beispiel | Ersatz, wenn es fehlt |
|---|---|---|
| `bit_depth` | `10` | WebCodecs-Kennung, soweit eindeutig |
| `variant` oder `hdr` | `"HDR10+"`, `"Dolby Atmos"` | bei AAC die WebCodecs-Kennung |

Meldet der StreamAnalyzer diese Felder künftig, prüft StreamTest sie ohne Änderung.

## Entscheidungen

* **Prozess je Testfall:** Ein Absturz trifft nur diesen Fall, nie die App.
* **Fester Katalog:** Keine Pfade oder Adressen aus Anfragen, damit die App nicht zum Öffnen fremder Dateien oder Netzziele dient.
* **Sollwerte aus zwei Werkzeugen:** FFmpeg allein würde Fehler verdecken, die der StreamAnalyzer mit FFmpeg teilt.
* **Image ohne Betriebssystem:** `scripts/rootfs.sh` kopiert nur beide Programme und ihre Bibliotheken.
