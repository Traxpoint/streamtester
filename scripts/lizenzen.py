#!/usr/bin/env python3
"""Ordnet jeder Testdatei einen Lizenzstatus zu und schreibt Übersicht und Listen der Sammlung neu.

frei            Eine veröffentlichte Lizenz erlaubt Nutzung, Weitergabe und Änderung, auch kommerziell
                (ggf. mit Auflagen wie Namensnennung oder Copyleft)
eingeschraenkt  Es gibt eine Lizenz, sie beschränkt aber die Verwendung
ungeklaert      Keine Lizenz angegeben oder widersprüchliche Angaben: frei abrufbar heißt nicht frei nutzbar

Das ist eine technische Zuordnung nach den Angaben der Quellen, keine Rechtsberatung.

Aufruf: scripts/lizenzen.py <_Info/Sollwerte.json> <Ausgabeordner>
"""
import collections
import csv
import html
import json
import os
import re
import sys
import urllib.parse

FREI, ENG, UNKLAR = "frei", "eingeschraenkt", "ungeklaert"
NAME = {FREI: "frei", ENG: "eingeschränkt", UNKLAR: "ungeklärt"}

# Quelle: (Status, Lizenz, Grund). Geprüft an den Lizenzdateien der Repositories am 26.12.2026.
QUELLEN = {
    "chromium/chromium": (FREI, "BSD-3-Clause", ""),
    "androidx/media": (FREI, "Apache-2.0", ""),
    "ietf-wg-cellar/flac-test-files": (FREI, "CC0 1.0", ""),
    "Matroska-Org/matroska-test-files": (FREI, "CC BY (Blender Foundation, Namensnennung)", ""),
    "MPEGGroup/FileFormatConformance": (FREI, "BSD-3-Clause-Clear", ""),
    "AOMediaCodec/libiamf": (FREI, "BSD-3-Clause-Clear", ""),
    "AcademySoftwareFoundation/openapv": (FREI, "BSD-3-Clause", ""),
    "DolbyLaboratories/dlb_mp4base": (FREI, "BSD-3-Clause", ""),
    "quietvoid/hdr10plus_tool": (FREI, "MIT; Bildmaterial Tears of Steel, CC BY", ""),
    "Netflix/photon": (FREI, "Apache-2.0", ""),
    "ebu/pi-list": (FREI, "GPL-3.0", ""),
    "NEOAdvancedTechnology/ST2110_pcap_zoo": (FREI, "GPL-2.0-or-later", ""),
    "openitu/STL": (FREI, "ITU-T Software Tools' General Public License", ""),
    "bbc/bmx": (FREI, "BSD-3-Clause", ""),
    "ebu/ebu_adm_renderer": (FREI, "BSD-3-Clause-Clear", ""),
    "gopro/cineform-sdk": (FREI, "Apache-2.0 oder MIT", ""),
    "wireshark/wireshark": (FREI, "GPL-2.0-or-later", ""),
    "StreamTest": (FREI, "CC0 1.0", ""),
    "Fraunhofer-IIS/mpegh-test-content": (ENG, "CC BY-NC-ND 4.0", "nicht kommerziell, keine Bearbeitung"),
    "uclouvain/openjpeg-data": (ENG, "COPYRIGHT-Datei der JPEG-2000-Konformitätsdaten", "nur für JPEG-2000-Implementierungen und deren Konformitätstests"),
    "ISO": (ENG, "ISO-Kundenlizenz", "nur für die Zwecke der jeweiligen Norm, unverändert"),
    "webmproject/vp8-test-vectors": (UNKLAR, "keine angegeben", "Repository ohne Lizenzdatei"),
    "cisco/openh264": (UNKLAR, "BSD-2-Clause (Repository)", "Konformitätsströme des JVT; ob Cisco sie unter BSD stellen darf, ist nicht angegeben"),
    "ITU": (UNKLAR, "keine angegeben", "frei abrufbar, ohne Lizenzangabe"),
    "Dolby": (UNKLAR, "keine angegeben", "Online Delivery Kit, frei abrufbar, ohne Lizenzangabe"),
    "Fraunhofer IIS": (UNKLAR, "keine angegeben", "frei abrufbar, ohne Lizenzangabe"),
    "FFmpeg FATE-Suite": (UNKLAR, "keine angegeben", "Testarchiv ohne Lizenzangabe zu den einzelnen Dateien"),
}
# Einzelne Dateien, deren Herkunft von der Lizenz ihres Repositories abweicht: (Quelle, Muster, Grund)
AUSNAHMEN = [
    ("chromium/chromium", r"glass-blowing2", "laut Chromium aus Dolbys Entwicklerbereich übernommen"),
    ("Netflix/photon", r"meridian|IAB/CompleteIMP/", "Bildmaterial Meridian: 2016 als CC BY-NC-ND veröffentlicht, Netflix nennt heute CC BY 4.0"),
    ("ebu/pi-list", r"PTP_at_clock|ptpv1|ptpv2", "laut EBU von Dritten übernommen (CloudShark, FreeCores, Wireshark-Wiki)"),
    ("uclouvain/openjpeg-data", r"JPEG_2000/HTJ2K/", "kein Copyright-Vermerk zu diesen Dateien"),
]


def status(datei, quelle):
    s, lizenz, grund = QUELLEN[quelle]
    for q, muster, g in AUSNAHMEN:
        if q == quelle and re.search(muster, datei, re.I):
            return UNKLAR, lizenz if s == FREI else "keine angegeben", g
    return s, lizenz, grund


def technik(r):
    v = [r["Video_Codec"], r["Video_Profil"], f"{r['Breite']}×{r['Hoehe']}" if r["Breite"] else "", r["Pixelformat"]] if r["Video_Codec"] else []
    a = [r["Audio_Codec"], r["Audio_Profil"], f"{r['Abtastrate']} Hz" if r["Abtastrate"] else "", f"{r['Kanaele']} Kan." if r["Kanaele"] else ""] if r["Audio_Codec"] else []
    return " + ".join(" ".join(str(x) for x in t if x) for t in (v, a) if t) or "–"


CSS = """:root{color-scheme:light dark}body{font:16px/1.5 system-ui,sans-serif;max-width:1240px;margin:2rem auto;padding:0 1rem}
input,select{font:inherit;padding:.5rem;margin:0 .5rem 1rem 0}details{border-top:1px solid #8886;padding:.5rem 0}summary{cursor:pointer;font-weight:600}
summary span,small{font-weight:400;opacity:.8}table{width:100%;border-collapse:collapse;font-size:.88rem}
td,th{text-align:left;padding:.35rem .5rem;border-bottom:1px solid #8884;vertical-align:top;overflow-wrap:anywhere}th:first-child{width:30%}
.m{display:inline-block;font-weight:600;color:light-dark(#9a3412,#fdba74)}.m::before{content:"⚠ "}"""
JS = r"""const $=i=>document.getElementById(i);function f(){const w=$('q').value.toLowerCase().split(/\s+/).filter(Boolean);
document.querySelectorAll('details').forEach(d=>{let n=0;d.querySelectorAll('tr[data-s]').forEach(r=>{const t=(d.dataset.k+r.textContent).toLowerCase();
const ok=w.every(x=>t.includes(x))&&(!$('s').value||r.dataset.s===$('s').value)&&(!$('l').value||($('l').value==='nicht'?r.dataset.l!=='frei':r.dataset.l===$('l').value));
r.hidden=!ok;n+=ok});d.hidden=!n;d.querySelector('b').textContent=n;if(w.length)d.open=true})}$('q').oninput=$('s').onchange=$('l').onchange=f"""


def main(src, ziel):
    rows = json.load(open(src, encoding="utf-8"))
    for r in rows:
        s, r["Lizenz"], r["Lizenz_Grund"] = status(r["Datei"], r["Quelle"])
        r["Lizenz_Status"] = NAME[s]
    os.makedirs(os.path.join(ziel, "_Info"), exist_ok=True)
    json.dump(rows, open(os.path.join(ziel, "_Info", "Sollwerte.json"), "w", encoding="utf-8"), ensure_ascii=False, indent=1)

    def write(name, data, keys):
        with open(os.path.join(ziel, "_Info", name), "w", newline="", encoding="utf-8-sig") as f:
            w = csv.DictWriter(f, keys, delimiter=";", extrasaction="ignore")
            w.writeheader()
            w.writerows(data)

    write("Sollwerte.csv", rows, rows[0].keys())
    marked = [r for r in rows if r["Lizenz_Status"] != "frei"]
    write("Nicht_frei_lizenziert.csv", marked, ["Datei", "Lizenz_Status", "Lizenz", "Lizenz_Grund", "Quelle", "URL"])
    med = [r for r in rows if r["Testart"] != "Begleitdatei"]
    n = collections.Counter(r["Lizenz_Status"] for r in med)
    e, groups = html.escape, collections.defaultdict(list)
    for r in med:
        k = r["Kategorie"].split("/")
        groups["/".join(k[: 3 if "HDR" in k else 2])].append(r)
    b = []
    for k, l in sorted(groups.items()):
        bad = sum(r["Lizenz_Status"] != "frei" for r in l)
        mark = f' <span class="m">{bad} ohne freie Lizenz</span>' if bad else ""
        b.append(f'<details data-k="{e(k)} "><summary>{e(k.replace("_", " "))} <span><b>{len(l)}</b> Dateien</span>{mark}</summary>'
                 "<table><tr><th>Datei<th>Technik<th>Herkunft<th>Lizenz<th>Testart<th>Prüfung</tr>")
        for r in l:
            free = r["Lizenz_Status"] == "frei"
            lic = e(r["Lizenz"]) if free else f'<span class="m">{e(r["Lizenz_Status"])}</span><br><small>{e(r["Lizenz"])}: {e(r["Lizenz_Grund"])}</small>'
            b.append(f'<tr data-s="{e(r["Status"])}" data-l="{e(r["Lizenz_Status"])}"><td><a href="{urllib.parse.quote(r["Datei"])}">{e(r["Datei"].split("/", 2)[2])}</a>'
                     f'<td>{e(technik(r))}<td><a href="{e(r["URL"])}">{e(r["Quelle"])}</a><br><small>{e(r["Status"])}</small><td>{lic}<td>{e(r["Testart"])}<td>{e(r["Pruefung"])}</tr>')
        b.append("</table></details>")
    kopf = (f"<p>{len(med)} Mediendateien. <b>{n['frei']}</b> stehen unter einer freien Lizenz. "
            f'<span class="m">{len(med) - n["frei"]} sind markiert</span>: {n["eingeschränkt"]} eingeschränkt lizenziert, {n["ungeklärt"]} mit ungeklärter Lizenz. '
            "Markierte Dateien nur intern zum Testen verwenden und vor Weitergabe die Rechte klären. Zuordnung nach den Angaben der Quellen, keine Rechtsberatung.</p>")
    opts = "".join(f"<option>{x}</option>" for x in ("offiziell", "Kopie offizieller Datei", "inoffiziell"))
    page = ('<!DOCTYPE html><html lang="de"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>AV-Testdateien</title>'
            f"<style>{CSS}</style><h1>AV-Testdateien</h1>{kopf}"
            '<input id=q placeholder="Suchen, z. B. hevc 10le" size=30 aria-label="Suchen"><select id=s aria-label="Herkunft"><option value="">Alle Quellen</option>'
            f'{opts}</select><select id=l aria-label="Lizenz"><option value="">Alle Lizenzen</option><option value="frei">nur freie</option><option value="nicht">nur markierte</option>'
            '<option value="eingeschränkt">eingeschränkt</option><option value="ungeklärt">ungeklärt</option></select>' + "".join(b) + f"<script>{JS}</script></html>")
    open(os.path.join(ziel, "Uebersicht.html"), "w", encoding="utf-8").write(page)
    print(f"{len(rows)} Dateien, davon {len(med)} Mediendateien: {dict(n)}")
    for k, v in collections.Counter((r["Quelle"], r["Lizenz_Status"]) for r in med).most_common():
        if k[1] != "frei":
            print(f"  {v:4} {k[1]:14} {k[0]}")


if __name__ == "__main__":
    main(*sys.argv[1:3])
