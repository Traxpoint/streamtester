# Befunde zum StreamAnalyzer

[Zurück zur Übersicht](../README.md#dokumentation) · Stand 28.12.2026, FFmpeg 9.1

## Stand der Korrekturen

| Version | Stufe 1 | Stufe 2 | Abweichung | Unvollständig |
|---|---|---|---|---|
| 0.2.3 und 0.3.4 | 70 von 70 | 816 von 984 | 51 | 117 |
| Branch `claude/formaterkennung` | 70 von 70 | 980 von 984 | 2 | 2 |

Keine Abstürze oder Zeitüberschreitungen. Offen bleiben auf dem Branch:

* 2 JPEG-2000-Dateien in MXF: Dolby Vision wird als HDR10 gemeldet, FFmpeg liest die Angabe dort nicht aus.
* 1 HEVC-Datei: HLG steht nur in den Bilddaten, nicht in den Farbangaben.
* 1 DTS-HD-Datei in TS: Codec stimmt, aber Abtastrate, Kanäle und Variante fehlen.

Beim Test in Chrome zusätzlich gefunden und auf dem Branch behoben: AV1 aus MP4 blieb schwarz. Die falschen VP9-Kennungen störten Chrome dagegen nicht.

Mit dem älteren FFmpeg 6.1 (Ubuntu 24.04) erreicht der Branch 66 von 70 und 880 von 984.

## Ausgangslage: 0.2.3

| Stufe | Bestanden | Abweichung | Unvollständig | Absturz oder Zeitüberschreitung |
|---|---|---|---|---|
| 1 | 70 von 70 | 0 | 0 | 0 |
| 2 | 816 von 984 | 51 | 117 | 0 |

### Abweichungen

| Dateien | Befund | Ursache |
|---|---|---|
| 40 | MPEG-H 3D Audio in Transportströmen wird als MP3 gemeldet | FFmpeg kennt den Streamtyp `0x2D` nicht und rät am Inhalt; `ffprobe` 9.1 meldet dasselbe. Abhilfe im StreamAnalyzer: Streamtyp selbst auswerten |
| 6 | VP9 und AV1 mit 10 oder 12 Bit erhalten eine WebCodecs-Kennung für 8 Bit | `webcodecs_name` in `src/media.rs`: Endung `08` steht fest im Code, bei VP9 auch Profil und Level |
| 4 | xHE-AAC wird als AAC-LC gekennzeichnet (`mp4a.40.2` statt `mp4a.40.42`) | `webcodecs_name` unterscheidet nur HE-AAC und HE-AAC v2 |
| 1 | DTS-HD im Transportstrom wird als MP3 gemeldet | Erkennung durch FFmpeg |

### Fehlende Angaben

| Dateien | Nicht gemeldet |
|---|---|
| 92 | Bittiefe über 8 (bei 3 davon zusätzlich die HDR-Art) |
| 25 | nur die Variante: Dolby Vision 8, Dolby Atmos 5, HLG 3, HDR10+ 3, DTS-HD MA 3, HDR10 2, DTS:X 1 |

Abhilfe: im StreamAnalyzer die Felder `bit_depth` und `variant` oder `hdr` ausgeben, siehe [Architektur](architektur.md#erwartete-ausgabe-des-prüflings).
