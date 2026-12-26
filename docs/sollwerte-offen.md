# Offene Sollwerte

Erzeugt von `scripts/sollwerte.py` mit FFmpeg n9.1 und MediaInfo. Bei diesen Dateien widersprechen sich die Werkzeuge; der jeweilige Wert wird in Stufe 2 nicht geprüft (Ausnahme: beim Codec ist angegeben, was zählt).

| Datei | Widerspruch |
|---|---|
| 01_Video/Canopus_HQ/hqx422.avi | bit: FFmpeg 10, MediaInfo 8 |
| 01_Video/H.265_HEVC/FFmpeg-Sonderfaelle/paramchange_yuv420p_yuv420p10.hevc | breite: FFmpeg 1056, MediaInfo 416; hoehe: FFmpeg 8440, MediaInfo 240; bit: FFmpeg 8, MediaInfo 10 |
| 01_Video/H.265_HEVC/MPEG-Konformitaet_HEVC-in-MP4/aggr_hvc1.mp4 | hoehe: FFmpeg 540, MediaInfo 544 |
| 01_Video/H.266_VVC/MPEG-Konformitaet_VVC-in-MP4/RA_BodeMuseum_mixed_res_qp37.mp4 | breite: FFmpeg 1280, MediaInfo 3840; hoehe: FFmpeg 720, MediaInfo 2160 |
| 01_Video/MPEG-4_Part2/FFmpeg/mpeg4_sstp_dpcm.m4v | bit: FFmpeg 10, MediaInfo 8 |
| 01_Video/VP9/libvpx-Testvektoren/vp90-2-05-resize.ivf | breite: FFmpeg 352, MediaInfo 320; hoehe: FFmpeg 288, MediaInfo 240 |
| 02_Audio/DTS/sample_dts_hd_across_pes.ts | Codec: FFmpeg mp3, MediaInfo DTS; geprüft wird DTS |
| 02_Audio/Dolby_E/16-11.dolby_e.raw | abtastrate: FFmpeg 44800, MediaInfo 48000 |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_01_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_01_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_02_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_02_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_03_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_03_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_04_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_04_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_05_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_05_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_06_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_06_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_07_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_07_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_09_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_09_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_10_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_10_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_11_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_11_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_12_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_12_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_13_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_13_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_14_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_14_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_15_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_15_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_16_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_16_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_17_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_17_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_18_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_18_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_19_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_19_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_20_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_cicp_20_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_config_change_cicp_2_14_6_baseline_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/MPEG-H_3D_Audio/Kanalkonfigurationen/mpegh_config_change_cicp_2_14_6_lc_baseline_compatible_32kbps_single.ts | Codec: FFmpeg mp3, MediaInfo MPEG-H 3D Audio; geprüft wird MPEG-H 3D Audio |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector01.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector02.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector03.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector04.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector05.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector06.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector07.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector08.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector09.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector10.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector11.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/RFC6716-Testvektoren/testvector12.mka | abtastrate: FFmpeg 48000, MediaInfo 44100 |
| 02_Audio/Opus/bbb_6ch_8kHz_opus.ogg | abtastrate: FFmpeg 48000, MediaInfo 8000 |
| 02_Audio/SMPTE_302M_Dolby_E_in_TS/s302_20bits_DolbyE_20bits.ts | kanaele: FFmpeg 2, MediaInfo 6 |
| 02_Audio/SMPTE_302M_Dolby_E_in_TS/s302_24bits_DolbyE_20bits.ts | kanaele: FFmpeg 2, MediaInfo 6 |
| 03_Container/MP4_ISOBMFF/rtp_rtcp_reception_hint_tracks_v2.mp4 | breite: FFmpeg 640, MediaInfo 800; hoehe: FFmpeg 480, MediaInfo 600 |
| 03_Container/MP4_ISOBMFF/timed-metadata.mp4 | abtastrate: FFmpeg 48000, MediaInfo 11025; kanaele: FFmpeg 2, MediaInfo 3 |
| 03_Container/MPEG-TS/FFmpeg/pmtchange.ts | kanaele: FFmpeg 6, MediaInfo 2 |
| 03_Container/MXF_IMF/Broadcast-MXF/Meridian-Apple_ProResProxy-HDR10.mxf | bit: FFmpeg 10, MediaInfo 12 |
| 03_Container/MXF_IMF/Broadcast-MXF/Sony-00001.mxf | hoehe: FFmpeg 608, MediaInfo 576 |
| 03_Container/MXF_IMF/D10/sample.mxf | hoehe: FFmpeg 608, MediaInfo 576 |
| 03_Container/Weitere/sample.flv | kanaele: FFmpeg 1, MediaInfo 2 |
