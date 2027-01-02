# Bedienung

[Zurück zur Übersicht](../README.md#dokumentation)

## Weboberfläche

1. **Anmelden.** Beim ersten Mal `admin` / `password`, danach verlangt die App ein eigenes Passwort (mindestens 8 Zeichen).
2. **Stufe wählen.** Stufe 1 dauert Sekunden, Stufe 2 je nach Rechner einige Minuten.
3. **Test starten.** Es läuft immer nur ein Test. Er läuft weiter, wenn du die Seite schließt; ein Abbruch ist nur durch Neustart des Containers möglich.
4. **Ergebnis lesen.** Liste durchsuchen oder nach Ergebnis filtern, in Stufe 1 auch nach Bereich. Der Dateiname führt zur Quelle.
5. **Als CSV laden** speichert den angezeigten Lauf für Excel oder LibreOffice.

Frühere Läufe stehen im Feld „Lauf“; die letzten 50 bleiben erhalten. Sprache (Deutsch, Englisch) und Passwort lassen sich oben ändern.

⚠ neben einer Datei heißt: Lizenz eingeschränkt oder ungeklärt, nicht ohne Klärung weitergeben ([Testdaten](testdaten.md#lizenzstatus)).

## Ergebnisse

| Ergebnis | Bedeutung |
|---|---|
| Bestanden | alle geprüften Angaben stimmen |
| Abweichung | Datei gelesen, aber Codec oder ein Sollwert stimmt nicht |
| Unvollständig | alles Gemeldete stimmt, aber verlangte Angaben (z. B. Bittiefe, HDR-Art) fehlen |
| Nicht erkannt | StreamAnalyzer meldet einen Fehler |
| Absturz | Prozess durch Signal oder Rust-Panic beendet |
| Zeitüberschreitung | keine Antwort innerhalb von `TEST_TIMEOUT` (30 s) |
| Übersprungen | Testdatei nicht vorhanden |
| Test ungültig | Testdatei nicht lesbar oder verändert, oder StreamAnalyzer nicht startbar: keine Aussage |

Stufe 1 prüft nur den Codec. „Bestanden“ heißt bei Dolby Atmos oder HDR10+ dort nur, dass der Grundcodec stimmt; die Variante prüft Stufe 2. Bei den 171 Robustheitsfällen der Stufe 2 gilt auch eine saubere Fehlermeldung als bestanden.

## Kommandozeile

Für CI oder schnelle Prüfungen ohne Oberfläche und Anmeldung:

```bash
docker run --rm -v "$PWD/AV-Testdateien:/testdaten:ro" streamtest:0.2.3 run --stufe 2
```

| Option | Wirkung |
|---|---|
| `--stufe 1` / `2` | Schnelltest (Standard) oder Volltest |
| `--json` | vollständiger Lauf als JSON statt Text |
| `--strict` | jedes Ergebnis außer „Bestanden“ ist ein Fehler, auch „Übersprungen“ |

Exit-Code 0: kein Absturz und keine Zeitüberschreitung. Exit-Code 1: Absturz, Zeitüberschreitung, nichts geprüft oder (mit `--strict`) nicht alles bestanden.

Weitere Befehle: `serve` (Weboberfläche, Standard) und `healthcheck` (für Docker). `--help` zeigt alle Optionen.
