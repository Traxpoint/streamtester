# Befunde: StreamAnalyzer 0.2.3 mit FFmpeg 9.1

[Zurück zur Übersicht](../README.md#dokumentation) · Stand 27.12.2026, StreamTest 0.2.1

| Stufe | Bestanden | Abweichung | Unvollständig | Absturz oder Zeitüberschreitung |
|---|---|---|---|---|
| 1 | 70 von 70 | 0 | 0 | 0 |
| 2 | 816 von 984 | 51 | 117 | 0 |

## Abweichungen

| Dateien | Befund | Ursache |
|---|---|---|
| 40 | MPEG-H 3D Audio in Transportströmen wird als MP3 gemeldet | FFmpeg kennt den Streamtyp `0x2D` nicht und rät am Inhalt; `ffprobe` 9.1 meldet dasselbe. Abhilfe im StreamAnalyzer: Streamtyp selbst auswerten |
| 6 | VP9 und AV1 mit 10 oder 12 Bit erhalten eine WebCodecs-Kennung für 8 Bit | `webcodecs_name` in `src/media.rs`: Endung `08` steht fest im Code, bei VP9 auch Profil und Level |
| 4 | xHE-AAC wird als AAC-LC gekennzeichnet (`mp4a.40.2` statt `mp4a.40.42`) | `webcodecs_name` unterscheidet nur HE-AAC und HE-AAC v2 |
| 1 | DTS-HD im Transportstrom wird als MP3 gemeldet | Erkennung durch FFmpeg |

Folge der falschen Kennungen: Ein Browser kann den Decoder falsch einrichten. Das ist aus dem Code abgeleitet, nicht im Browser geprüft.

## Fehlende Angaben

| Dateien | Nicht gemeldet |
|---|---|
| 92 | Bittiefe über 8 (bei 3 davon zusätzlich die HDR-Art) |
| 25 | nur die Variante: Dolby Vision 8, Dolby Atmos 5, HLG 3, HDR10+ 3, DTS-HD MA 3, HDR10 2, DTS:X 1 |

Abhilfe: im StreamAnalyzer die Felder `bit_depth` und `variant` oder `hdr` ausgeben, siehe [Architektur](architektur.md#erwartete-ausgabe-des-prüflings).
