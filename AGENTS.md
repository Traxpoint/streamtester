# AGENTS.md – StreamTest

Schwesterprojekt von AV Pilot und StreamAnalyzer; deren Regeln gelten weiter.

## Regeln
- **Keine Live-Quellen über den Controller.** Geöffnet werden nur Dateien aus `tests/schnelltest.json` und `tests/volltest.json`, nie Pfade oder Adressen aus einer Anfrage.
- Der Prüfling läuft je Testfall als eigener Prozess mit Zeit- und Speichergrenze. Sein Absturz ist ein Ergebnis, nie ein Fehler der App.
- Ins Image nur Testdateien mit klarer Lizenz zur Weitergabe (`mitgeliefert: true`), sonst aus `/testdaten`.
- Adressen im Frontend immer relativ (Pfad-Präfix auf dem Align Controller). Texte in `static/i18n.js` immer Deutsch und Englisch.
- Keine Geheimnisse, internen Adressen oder als vertraulich gekennzeichneten Herstellerunterlagen ins Repository.
- Ändert sich Verhalten, API oder eine Einstellung, die passende Datei in `docs/` und bei Schutzmaßnahmen `SECURITY.md` anpassen.

## Aufbau
- `tests/volltest.json` nie von Hand ändern: `scripts/sollwerte.py` erzeugt ihn. Sollwerte nie allein aus FFmpeg ableiten, wenn MediaInfo etwas anderes sagt (FFmpeg meldet MPEG-H in TS als MP3).
- FFmpeg-Version: `FFMPEG_VERSION` und `FFMPEG_COMMIT` im Dockerfile, danach Sollwerte neu erzeugen.
- `runner.rs` Testkataloge, Prozessstart, Bewertung (`judge`), Läufe (`DATA_DIR/laeufe`, letzte 50), CSV.
- `server.rs` axum: Anmeldung, `/api/tests`, `/api/runs`, `/health`; CSP ohne Inline-Code; Herkunftsprüfung bei POST.
- `apphub.rs` Pfad-Präfix, `APP_ID`, `align-app.json` (aus AV Pilot verschlankt).
- `auth.rs`, `fsutil.rs`, `sync.rs`, `tls.rs`, `health.rs` aus StreamAnalyzer übernommen; Korrekturen dort und hier nachziehen.
- `scripts/rootfs.sh` stellt das Laufzeit-Image (`FROM scratch`) aus Programmen und Bibliotheken zusammen.

## Neuer Testfall
Eintrag in `tests/schnelltest.json`; Codec-Namen klein und ohne Sonderzeichen, wie `stream-analyzer probe` sie ausgibt. Den Sollwert aus der Datei ermitteln (z. B. ffprobe), nicht aus dem Dateinamen. Ablauf: `docs/testdaten.md`. Bei `mitgeliefert: true` Datei nach `testdaten/` und Lizenz in `LIZENZEN-TESTDATEN.md`.

## Offen
- Netzwerkmitschnitte (ST 2110, SRT, RIST) als Stufe 3; dafür müsste der StreamAnalyzer PCAP lesen oder die Mitschnitte müssten abgespielt werden.
