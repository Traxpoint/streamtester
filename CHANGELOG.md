# Changelog

## 0.2.3 – 2027-01-02

- Gebaut und geprüft mit dem aktuellen Rust-Release (1.101.0, bisher 1.97), Basis-Images wie bei AV Pilot per Prüfsumme festgelegt.
- Jedes Image wird vor der Veröffentlichung in beiden Betriebsarten gestartet (`scripts/probestart.sh`): als Docker-Container und wie auf dem Align Controller.
- Releases enthalten Referenz und Digest des Images für den Align AppHub.
- Umzug in das Repository https://github.com/Traxpoint/streamtester. Der Git-Verlauf wurde dabei um zwei Testdateien mit ungeklärter Lizenz bereinigt.

## 0.2.2 – 2026-12-28

- Prüfling im Image ist StreamAnalyzer 0.3.5 (bisher 0.2.3): 980 statt 816 von 984 Dateien des Volltests bestehen.
- Sollwert berichtigt: v410 hat 10 Bit, nicht 8 (gepackte Pixelformate in `scripts/sollwerte.py`).
- Dokumentation vollständig: Bedienung, Betrieb, API, Architektur, Testdaten, Entwicklung, Befunde; Sicherheit mit bekannten Grenzen und Checkliste.
- Der Schnellstart bindet nur an `127.0.0.1` und startet den Container mit eingeschränkten Rechten.

## 0.2.1 – 2026-12-26

- Testdateien ohne freie Lizenz sind in Oberfläche und CSV mit ⚠ bzw. Lizenzstatus markiert.
- Zwei Dateien mit ungeklärter Lizenz (VP8-Testvektor, Dolby-Vision-Ausschnitt) sind nicht mehr im Image; VP8 nutzt jetzt eine Chromium-Datei.
- Neu: `scripts/lizenzen.py` für Lizenzstatus und Übersicht der Sammlung.

## 0.2.0 – 2026-12-26

- **Stufe 2 (Volltest):** 983 Dateien. 812 mit Sollwerten für Auflösung, Bittiefe, Abtastrate, Kanäle und Variante (HDR10+, Dolby Vision, Atmos …), 171 fehlerhafte, verschlüsselte oder seltene Dateien als Robustheitstest.
- Neues Ergebnis „Unvollständig“: Grundformat stimmt, verlangte Angaben fehlen.
- Abstürze in Nebenthreads des Prüflings werden erkannt.
- Der StreamAnalyzer im Image nutzt FFmpeg 9.1 (vorher 6.1).
- SpeedHQ wird mit einem Testbild in AVI geprüft; Rohdaten sind am Inhalt nicht erkennbar.

## 0.1.0 – 2026-12-26

Erste Version: Schnelltest mit 70 Testfällen, Weboberfläche, CSV, Kommandozeile, Docker-Image für den Align Controller.
