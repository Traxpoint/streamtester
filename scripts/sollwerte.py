#!/usr/bin/env python3
"""Erzeugt tests/volltest.json (Stufe 2) aus der Sammlung AV-Testdateien.

Sollwerte kommen aus zwei unabhängigen Werkzeugen, ffprobe und MediaInfo. Widersprechen sie
sich, wird der Wert nicht geprüft und in docs/sollwerte-offen.md vermerkt.

Aufruf: scripts/sollwerte.py <AV-Testdateien> [ffprobe]
"""
import concurrent.futures as cf
import json
import os
import re
import subprocess
import sys

LIB = os.path.abspath(sys.argv[1])
FFPROBE = sys.argv[2] if len(sys.argv) > 2 else "ffprobe"
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def norm(s):
    return re.sub(r"[^a-z0-9]", "", (s or "").lower())


def num(v):
    m = re.match(r"\d+", str(v or ""))
    return int(m[0]) if m and int(m[0]) else None


def run(cmd):
    try:
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=60, errors="replace")
        return json.loads(r.stdout)
    except (ValueError, subprocess.TimeoutExpired):
        return {}


def depth(pix):
    if not pix:
        return None
    if re.match(r"(rgb|bgr)(48|a64)", pix):
        return 16
    # gepackte und halbgepackte 10/12/16-Bit-Formate: v30x, xv36, x2rgb10, y210, p210, p416 …
    if m := re.match(r"(?:xv|v)(30|36|48)", pix):
        return int(m[1]) // 3
    if m := re.match(r"[py][0-4](10|12|16)(?:le|be)$", pix):
        return int(m[1])
    m = re.search(r"(?:p|gray|gbrp|gbrap|xyz|x2rgb|x2bgr)(9|10|12|14|16)(?:le|be)$", pix)
    return int(m[1]) if m else 8


def variant(v, a):
    """Variante laut MediaInfo; v und a sind dessen Video- und Audiospur"""
    if v:
        hdr = " ".join(str(v.get(k, "")) for k in ("HDR_Format", "HDR_Format_Compatibility"))
        if "Dolby Vision" in hdr:
            return "Dolby Vision"
        if "HDR10+" in hdr:
            return "HDR10+"
        if "Vivid" in hdr:
            return "HDR Vivid"
        tr = v.get("transfer_characteristics", "")
        if tr == "PQ":
            return "HDR10" if "2086" in hdr else None
        return "HLG" if tr == "HLG" else None
    if a:
        text = " ".join(str(a.get(k, "")) for k in ("Format_Commercial_IfAny", "Format_AdditionalFeatures", "Format"))
        for key, name in (("Atmos", "Dolby Atmos"), ("DTS:X", "DTS:X"), ("DTS-HD Master", "DTS-HD MA"), ("USAC", "xHE-AAC"), ("HE-AACv2", "HE-AAC v2"), ("HE-AAC", "HE-AAC")):
            if key in text:
                return name
    return None


def examine(o):
    path = os.path.join(LIB, o["Datei"])
    ff = run([FFPROBE, "-v", "error", "-show_streams", "-of", "json", path]).get("streams", [])
    media = run(["mediainfo", "--Output=JSON", path]).get("media") or {}
    tracks = media.get("track", [])
    known = [s for s in ff if s.get("codec_name") not in (None, "none", "unknown")]
    v = next((s for s in known if s["codec_type"] == "video" and not s.get("disposition", {}).get("attached_pic")), None)
    a = next((s for s in known if s["codec_type"] == "audio"), None)
    mv = next((t for t in tracks if t["@type"] == "Video"), None)
    ma = next((t for t in tracks if t["@type"] == "Audio"), None)
    soll, offen, einfach = {}, [], []
    # FFmpeg hält manche Transportströme für MP3 (MPEG-H, DTS über mehrere PES): dort zählt MediaInfo
    wrong = {"DTS": "dts", "MPEG-H 3D Audio": "mpegh_3d_audio"}.get((ma or {}).get("Format"))
    if a and wrong and a["codec_name"] == "mp3":
        offen.append(f"Codec: FFmpeg mp3, MediaInfo {ma['Format']}; geprüft wird {ma['Format']}")
        a = {"codec_name": wrong, "sample_rate": ma.get("SamplingRate"), "channels": ma.get("Channels")}

    def value(key, one, two):
        if one and two and one != two:
            offen.append(f"{key}: FFmpeg {one}, MediaInfo {two}")
        elif one:
            soll[key] = one
            if not two:
                einfach.append(key)

    if v:
        value("breite", num(v.get("width")), num((mv or {}).get("Width")))
        value("hoehe", num(v.get("height")), num((mv or {}).get("Height")))
        bit = num(v.get("bits_per_raw_sample")) or depth(v.get("pix_fmt"))
        seen = num((mv or {}).get("BitDepth"))
        # 16-Bit-Pixelformate sind oft nur das Speicherformat, nicht die Bittiefe des Materials
        value("bit", None if bit == 16 and not seen else bit, seen)
    if a:
        value("abtastrate", num(a.get("sample_rate")), num((ma or {}).get("SamplingRate")))
        value("kanaele", num(a.get("channels")), num((ma or {}).get("Channels")))
    # Dolby Vision mit zwei Ebenen: die Angabe steht in der zweiten Videospur
    mv = next((t for t in tracks if t["@type"] == "Video" and "Dolby Vision" in str(t.get("HDR_Format"))), mv)
    if x := variant(mv if v else None, ma if a and not v else None):
        soll["variante"] = x
    return v, a, soll, offen, einfach


src = json.load(open(os.path.join(LIB, "_Info", "Sollwerte.json"), encoding="utf-8"))
# Netzwerkmitschnitte kann `probe` nicht öffnen; kopflose G.7xx-Rohdaten sind am Inhalt nicht erkennbar
src = [o for o in src if o["Testart"] != "Begleitdatei" and not o["Datei"].startswith("04_")
       and not (o["Quelle"] == "openitu/STL") and "/Untertitel/" not in o["Datei"]]
with cf.ThreadPoolExecutor(os.cpu_count()) as ex:
    found = list(ex.map(examine, src))
cases, report, single = [], [], 0
for o, (v, a, soll, offen, einfach) in zip(src, found):
    robust = o["Testart"] != "Positivtest" or not (v or a)
    frei = o["Lizenz_Status"] == "frei" and os.path.exists(os.path.join(ROOT, "testdaten", o["Datei"]))
    cases.append({
        "id": "v" + o["SHA256"][:8] + format(len(cases), "x"),
        "bereiche": ["/".join(o["Kategorie"].split("/")[1:]).replace("_", " ")],
        "titel": o["Datei"].split("/")[-1], "datei": o["Datei"],
        "video": [] if robust or not v else [norm(v["codec_name"])],
        "audio": [] if robust or not a else [norm(a["codec_name"])],
        "mitgeliefert": frei, "herkunft": o["Status"], "quelle": o["Quelle"], "lizenz": o["Lizenz"], "lizenz_status": o["Lizenz_Status"],
        "url": o["URL"], "sha256": o["SHA256"], "groesse": o["Groesse_Byte"],
        "art": "robust" if robust else "positiv", "soll": {} if robust else soll,
    })
    if not robust:
        single += bool(einfach)
        if offen:
            report.append(f"| {o['Datei']} | {'; '.join(offen)} |")
with open(os.path.join(ROOT, "tests", "volltest.json"), "w", encoding="utf-8") as f:
    f.write("[\n" + ",\n".join(json.dumps(c, ensure_ascii=False, separators=(",", ":")) for c in cases) + "\n]\n")
version = subprocess.run([FFPROBE, "-version"], capture_output=True, text=True).stdout.split()[2]
os.makedirs(os.path.join(ROOT, "docs"), exist_ok=True)
with open(os.path.join(ROOT, "docs", "sollwerte-offen.md"), "w", encoding="utf-8") as f:
    f.write(f"# Offene Sollwerte\n\nErzeugt von `scripts/sollwerte.py` mit FFmpeg {version} und MediaInfo. "
            "Bei diesen Dateien widersprechen sich die Werkzeuge; der jeweilige Wert wird in Stufe 2 nicht geprüft (Ausnahme: beim Codec ist angegeben, was zählt).\n\n"
            "| Datei | Widerspruch |\n|---|---|\n" + "\n".join(report) + "\n")
pos = sum(c["art"] == "positiv" for c in cases)
print(f"{len(cases)} Fälle: {pos} mit Sollwerten, {len(cases) - pos} Robustheit; "
      f"{len(report)} Dateien mit Widerspruch, {single} mit mindestens einem nur durch FFmpeg belegten Wert")
