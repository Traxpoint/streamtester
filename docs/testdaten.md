# Testdaten

[Zurück zur Übersicht](../README.md#dokumentation)

## Sammlung

Der Ordner `AV-Testdateien` (1.196 Mediendateien, 2,3 GB) gehört **nicht** ins Repository und ist in `.gitignore` und `.dockerignore` ausgeschlossen.

| Pfad | Inhalt |
|---|---|
| `01_Video` … `04_Netzwerk` | Dateien nach Standard |
| `Uebersicht.html` | durchsuchbare Liste mit Technik, Herkunft und Lizenz |
| `_Info/Sollwerte.json`, `.csv` | alle Angaben je Datei mit Quelle und SHA-256 |
| `_Info/Nicht_frei_lizenziert.csv` | markierte Dateien mit Grund |

Wer die Sammlung nicht hat, findet zu jedem Testfall `datei`, `url` und `sha256` in `tests/*.json`. Dateien unter genau diesem Pfad ablegen; StreamTest prüft die Prüfsumme.

## Lizenzstatus

| Status | Mediendateien | Umgang |
|---|---|---|
| frei | 699 | Nutzung und Weitergabe erlaubt, Auflagen der Lizenz beachten (Namensnennung, Copyleft) |
| ⚠ eingeschränkt | 162 | nur im Rahmen der Lizenz, z. B. nicht kommerziell oder nur für Tests der jeweiligen Norm |
| ⚠ ungeklärt | 335 | nur intern zum Testen, vor Weitergabe Rechte klären |

Zugeordnet wird überwiegend je Quelle, nicht je Einzeldatei. Das ist keine Rechtsberatung. Im Image und im Repository liegen nur Dateien mit Status „frei“: [Liste mit Quellen](../LIZENZEN-TESTDATEN.md). Bis 0.2.0 waren auch ein VP8-Testvektor und ein Dolby-Vision-Ausschnitt mit ungeklärter Lizenz enthalten; sie stehen noch im Git-Verlauf.

## Sollwerte der Stufe 2

Sie stammen aus FFmpeg 9.1 (`ffprobe`) und MediaInfo. Widersprechen sich beide, wird der Wert nicht geprüft; [diese 70 Dateien](sollwerte-offen.md) sind aufgeführt. Bei 274 Dateien ist mindestens ein Wert nur durch FFmpeg belegt. Dort bleiben gemeinsame Fehler von FFmpeg und StreamAnalyzer unerkannt.

Nicht im Katalog: Netzwerkmitschnitte, Untertitel und kopflose G.7xx-Rohdaten, weil `probe` sie nicht öffnen oder nicht am Inhalt erkennen kann.

## Neuer Testfall

**Stufe 1:**

1. Lizenz klären. Nur Dateien mit Status „frei“ dürfen `mitgeliefert: true` haben; sie kommen nach `testdaten/` und in `LIZENZEN-TESTDATEN.md`.
2. Codec aus der Datei ermitteln, nicht aus dem Dateinamen.
3. Eintrag in `tests/schnelltest.json` ergänzen. Codec-Namen klein und ohne Sonderzeichen, so wie `stream-analyzer probe` sie ausgibt.

```json
{"id": "vp8", "bereiche": ["streaming"], "titel": "VP8", "datei": "01_Video/VP8/bear-320x240.webm",
 "video": ["vp8"], "audio": ["vorbis"], "mitgeliefert": true, "herkunft": "inoffiziell",
 "quelle": "chromium/chromium", "lizenz": "BSD-3-Clause", "lizenz_status": "frei",
 "url": "https://…", "sha256": "…", "groesse": 219229}
```

**Stufe 2:** `tests/volltest.json` nie von Hand ändern. Datei in die Sammlung legen, Eintrag in `_Info/Sollwerte.json` ergänzen, eine neue Quelle in `scripts/lizenzen.py` aufnehmen, dann:

```bash
scripts/lizenzen.py AV-Testdateien/_Info/Sollwerte.json AV-Testdateien   # Lizenzstatus, Übersicht, CSV
scripts/sollwerte.py AV-Testdateien [ffprobe]                            # Katalog; braucht mediainfo
cargo test
```

Fremde Mediendateien vor der Aufnahme nur im Container oder in einer anderen abgeschotteten Umgebung öffnen.
