//! Stufe 1 (Schnelltest) und Stufe 2 (Volltest): startet den Prüfling
//! (`stream-analyzer probe <datei>`) für jeden Testfall als eigenen Prozess. Ein Absturz oder Hänger trifft damit nur diesen Testfall, nie die App.
//!
//! Geöffnet werden ausschließlich die Dateien aus dem fest eingebauten Katalog, nie Adressen
//! oder Pfade aus einer Anfrage. Es laufen keine Live-Quellen über den Controller.

use crate::sync::lk;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::io::AsyncReadExt;

const MAX_OUTPUT: u64 = 1024 * 1024;
const MEM_LIMIT: u64 = 2 * 1024 * 1024 * 1024;
const KEEP_RUNS: usize = 50;

/// Was ein Testfall verlangt
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// erkennen und Sollwerte treffen
    #[default]
    Positiv,
    /// fehlerhafte, verschlüsselte oder exotische Datei: nur kein Absturz und kein Hänger
    Robust,
}

/// Sollwerte der Stufe 2; fehlende Werte werden nicht geprüft
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Target {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub breite: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hoehe: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abtastrate: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kanaele: Option<u64>,
    /// z. B. "HDR10+", "Dolby Atmos", "HE-AAC v2"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub variante: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    pub id: String,
    pub bereiche: Vec<String>,
    pub titel: String,
    pub datei: String,
    /// Zulässige Codec-Namen (normalisiert); leer = nicht geprüft
    pub video: Vec<String>,
    pub audio: Vec<String>,
    pub mitgeliefert: bool,
    pub herkunft: String,
    pub quelle: String,
    pub lizenz: String,
    /// "frei", "eingeschränkt" oder "ungeklärt" (scripts/lizenzen.py)
    #[serde(default)]
    pub lizenz_status: String,
    pub url: String,
    pub sha256: String,
    pub groesse: u64,
    #[serde(default)]
    pub art: Kind,
    #[serde(default)]
    pub soll: Target,
}

/// Testkatalog der Stufe 1 oder 2
pub fn catalog(stage: u8) -> Vec<Case> {
    let json = match stage {
        2 => include_str!("../tests/volltest.json"),
        _ => include_str!("../tests/schnelltest.json"),
    };
    serde_json::from_str(json).expect("Testkatalog ist gültig")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Bestanden,
    /// Datei gelesen, aber Codec fehlt oder ist ein anderer
    Abweichung,
    /// Alles Gemeldete stimmt, aber der Prüfling liefert verlangte Angaben nicht
    Unvollstaendig,
    /// Prüfling meldet einen Fehler
    NichtErkannt,
    Absturz,
    Zeit,
    /// Testdatei nicht vorhanden (Sammlung nicht eingebunden)
    Uebersprungen,
    /// Testdatei beschädigt oder Prüfling nicht startbar: keine Aussage möglich
    Ungueltig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaseResult {
    pub id: String,
    pub ergebnis: Verdict,
    pub erkannt: String,
    pub meldung: String,
    pub ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    #[serde(default = "first_stage")]
    pub stufe: u8,
    pub start_ms: u64,
    pub ende_ms: Option<u64>,
    pub abgebrochen: bool,
    pub pruefling: String,
    pub gesamt: usize,
    pub benutzer: String,
    pub ergebnisse: Vec<CaseResult>,
}

fn first_stage() -> u8 {
    1
}

impl Run {
    pub fn count(&self, v: Verdict) -> usize {
        self.ergebnisse.iter().filter(|r| r.ergebnis == v).count()
    }
    /// Testfälle mit Aussage (ohne übersprungene und ungültige)
    pub fn tested(&self) -> usize {
        self.ergebnisse.len() - self.count(Verdict::Uebersprungen) - self.count(Verdict::Ungueltig)
    }
    pub fn summary(&self) -> String {
        format!(
            "{} von {} bestanden, {} Abstürze oder Zeitüberschreitungen",
            self.count(Verdict::Bestanden),
            self.tested(),
            self.count(Verdict::Absturz) + self.count(Verdict::Zeit)
        )
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

/// Kurzform der erkannten Ströme, z. B. "h264 1280×720 + aac 2 Kan."
fn describe(streams: &[serde_json::Value]) -> String {
    streams
        .iter()
        .filter(|s| matches!(s["kind"].as_str(), Some("video" | "audio")))
        .take(4)
        .map(|s| {
            let codec = match s["codec"].as_str().unwrap_or("") {
                "" | "none" => "unbekannt",
                c => c,
            };
            let (w, h, ch) = (&s["width"], &s["height"], &s["channels"]);
            if s["kind"] == "video" && w.as_u64().unwrap_or(0) > 0 {
                format!("{codec} {w}×{h}")
            } else if s["kind"] == "audio" && ch.as_u64().unwrap_or(0) > 0 {
                format!("{codec} {ch} Kan.")
            } else {
                codec.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

/// Bittiefe aus der WebCodecs-Kennung, soweit sie eindeutig darin steht
fn webcodec_depth(w: &str) -> Option<u64> {
    let p: Vec<&str> = w.split('.').collect();
    match *p.first()? {
        "av01" | "vp09" => p.get(3)?.parse().ok(),
        "hvc1" | "hev1" => match *p.get(1)? {
            "1" => Some(8),
            "2" => Some(10),
            _ => None,
        },
        "avc1" => match p.get(1)?.get(..2)? {
            "42" | "4D" | "58" | "64" => Some(8),
            "6E" => Some(10),
            _ => None,
        },
        _ => None,
    }
}

/// Variante aus eigenen Feldern des Prüflings (`variant`, `hdr`) oder der AAC-Kennung
fn variant(s: &serde_json::Value) -> Option<String> {
    for k in ["variant", "hdr"] {
        if let Some(v) = s[k].as_str().filter(|v| !v.is_empty()) {
            return Some(v.into());
        }
    }
    match s["webcodec"].as_str()? {
        "mp4a.40.5" => Some("HE-AAC".into()),
        "mp4a.40.29" => Some("HE-AAC v2".into()),
        "mp4a.40.42" => Some("xHE-AAC".into()),
        "mp4a.40.2" => Some("AAC-LC".into()),
        _ => None,
    }
}

/// Vergleicht die Ausgabe des Prüflings mit dem Sollwert.
pub fn judge(case: &Case, out: &serde_json::Value) -> (Verdict, String, String) {
    let empty = Vec::new();
    let streams = out["streams"].as_array().unwrap_or(&empty);
    let seen = describe(streams);
    if case.art == Kind::Robust {
        return (Verdict::Bestanden, seen, "ohne Absturz gelesen".into());
    }
    let (mut wrong, mut open) = (Vec::new(), Vec::new());
    let find = |kind: &str, want: &[String]| {
        streams
            .iter()
            .find(|s| s["kind"] == kind && want.contains(&norm(s["codec"].as_str().unwrap_or(""))))
    };
    let (video, audio) = (find("video", &case.video), find("audio", &case.audio));
    for (hit, label, want) in [(video, "Video", &case.video), (audio, "Audio", &case.audio)] {
        if hit.is_none() && !want.is_empty() {
            wrong.push(format!("{label}: erwartet {}", want.join(" oder ")));
        }
    }
    let t = &case.soll;
    let mut number = |s: Option<&serde_json::Value>, key: &str, label: &str, want: Option<u64>| {
        if let (Some(s), Some(want)) = (s, want) {
            match s[key].as_u64().unwrap_or(0) {
                0 => open.push(label.to_string()),
                got if got != want => {
                    wrong.push(format!("{label}: erwartet {want}, gemeldet {got}"))
                }
                _ => {}
            }
        }
    };
    number(video, "width", "Breite", t.breite);
    number(video, "height", "Höhe", t.hoehe);
    number(audio, "sample_rate", "Abtastrate", t.abtastrate);
    number(audio, "channels", "Kanäle", t.kanaele);
    if let (Some(v), Some(want)) = (video, t.bit) {
        let own = v["bit_depth"].as_u64().filter(|b| *b > 0);
        let web = webcodec_depth(v["webcodec"].as_str().unwrap_or(""));
        match own.or(web) {
            // Main 10 und High 10 dürfen auch 8 Bit enthalten
            Some(10) if want == 8 && own.is_none() => {}
            Some(got) if got != want => {
                let src = if own.is_some() {
                    ""
                } else {
                    " in der WebCodecs-Kennung"
                };
                wrong.push(format!("Bittiefe: erwartet {want}, gemeldet {got}{src}"));
            }
            None if want > 8 => open.push(format!("Bittiefe ({want})")),
            _ => {}
        }
    }
    if let (Some(s), Some(want)) = (video.or(audio), &t.variante) {
        match variant(s) {
            Some(got) if norm_variant(&got) != norm_variant(want) => {
                wrong.push(format!("Variante: erwartet {want}, gemeldet {got}"))
            }
            Some(_) => {}
            None => open.push(want.clone()),
        }
    }
    let missing = format!("nicht gemeldet: {}", open.join(", "));
    match (wrong.is_empty(), open.is_empty()) {
        (true, true) => (Verdict::Bestanden, seen, String::new()),
        (true, false) => (Verdict::Unvollstaendig, seen, missing),
        (false, true) => (Verdict::Abweichung, seen, wrong.join("; ")),
        (false, false) => (
            Verdict::Abweichung,
            seen,
            format!("{}; {missing}", wrong.join("; ")),
        ),
    }
}

/// "HDR10+" und "HDR10" müssen unterscheidbar bleiben
fn norm_variant(s: &str) -> String {
    norm(&s.replace('+', "plus"))
}

pub struct Runner {
    pub analyzer: PathBuf,
    pub dirs: Vec<PathBuf>,
    pub runs_dir: PathBuf,
    pub timeout: Duration,
    pub jobs: usize,
    /// Kataloge der Stufen 1 und 2
    cases: [Vec<Case>; 2],
    current: Mutex<Option<Run>>,
}

impl Runner {
    pub fn new(
        analyzer: PathBuf,
        dirs: Vec<PathBuf>,
        data_dir: &Path,
        timeout: Duration,
        jobs: usize,
    ) -> Self {
        Runner {
            analyzer,
            dirs,
            runs_dir: data_dir.join("laeufe"),
            timeout,
            jobs: jobs.clamp(1, 16),
            cases: [catalog(1), catalog(2)],
            current: Mutex::new(None),
        }
    }

    pub fn cases(&self, stage: u8) -> &[Case] {
        &self.cases[usize::from(stage == 2)]
    }

    pub fn locate(&self, case: &Case) -> Option<PathBuf> {
        self.dirs
            .iter()
            .map(|d| d.join(&case.datei))
            .find(|p| p.is_file())
    }

    pub fn current(&self) -> Option<Run> {
        lk(&self.current).clone()
    }

    fn command(&self) -> tokio::process::Command {
        let mut c = tokio::process::Command::new(&self.analyzer);
        // Prüfling ohne Geheimnisse und ohne Einfluss der App-Umgebung starten
        c.env_clear().env("SA_TSDUCK", "off").env("RUST_LOG", "off");
        if let Some(v) = std::env::var_os("ANALYZER_LD_LIBRARY_PATH") {
            c.env("LD_LIBRARY_PATH", v);
        }
        c.stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .kill_on_drop(true);
        // SAFETY: setrlimit ist async-signal-sicher und fasst keinen Speicher des Elternprozesses an.
        unsafe {
            c.pre_exec(|| {
                for (what, v) in [(libc::RLIMIT_AS, MEM_LIMIT), (libc::RLIMIT_CORE, 0)] {
                    let l = libc::rlimit {
                        rlim_cur: v,
                        rlim_max: v,
                    };
                    if libc::setrlimit(what, &l) != 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                }
                Ok(())
            });
        }
        c
    }

    pub async fn analyzer_version(&self) -> String {
        let out = tokio::time::timeout(
            Duration::from_secs(10),
            self.command().arg("--version").output(),
        )
        .await;
        match out {
            Ok(Ok(o)) if o.status.success() => {
                let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
                // z. B. "FFmpeg 9.1", im Image gesetzt
                match std::env::var("ANALYZER_INFO") {
                    Ok(i) if !i.is_empty() => format!("{v} ({i})"),
                    _ => v,
                }
            }
            _ => "nicht startbar".into(),
        }
    }

    pub async fn run_case(&self, case: &Case) -> CaseResult {
        let t0 = Instant::now();
        let (ergebnis, erkannt, meldung) = self.examine(case).await;
        CaseResult {
            id: case.id.clone(),
            ergebnis,
            erkannt,
            meldung: meldung
                .chars()
                .filter(|c| !c.is_control())
                .take(300)
                .collect(),
            ms: t0.elapsed().as_millis() as u64,
        }
    }

    async fn examine(&self, case: &Case) -> (Verdict, String, String) {
        let none = String::new;
        let Some(path) = self.locate(case) else {
            return (
                Verdict::Uebersprungen,
                none(),
                "Testdatei fehlt: Sammlung nicht eingebunden".into(),
            );
        };
        let p = path.clone();
        let hash = tokio::task::spawn_blocking(move || file_sha256(&p)).await;
        match hash {
            Ok(Ok(h)) if h == case.sha256 => {}
            Ok(Err(e)) => {
                return (
                    Verdict::Ungueltig,
                    none(),
                    format!(
                        "Testdatei nicht lesbar: {e} (Abhilfe: chmod -R a+rX auf die Sammlung)"
                    ),
                )
            }
            _ => {
                return (
                    Verdict::Ungueltig,
                    none(),
                    "Testdatei beschädigt oder verändert (SHA-256)".into(),
                )
            }
        }
        let probe = self.execute_analyzer(&["probe"], &path).await;
        if case.art == Kind::Positiv {
            return match probe {
                Ok(v) => judge(case, &v),
                Err((v, m)) => (v, none(), m),
            };
        }
        // Robustheit: auch den Analyse- und Dekodierweg durchlaufen; eine saubere Fehlermeldung ist ein gutes Ergebnis
        let seen = match &probe {
            Ok(v) => describe(v["streams"].as_array().map_or(&[][..], Vec::as_slice)),
            Err((Verdict::NichtErkannt, _)) => none(),
            Err((v, m)) => return (*v, none(), m.clone()),
        };
        match self
            .execute_analyzer(&["analyze", "--seconds", "2"], &path)
            .await
        {
            Err((v, m)) if v != Verdict::NichtErkannt => (v, seen, format!("Analyse: {m}")),
            _ if probe.is_ok() => (Verdict::Bestanden, seen, "ohne Absturz gelesen".into()),
            _ => (Verdict::Bestanden, seen, "sauber abgewiesen".into()),
        }
    }

    /// Startet den Prüfling mit einer Datei und liefert sein JSON oder die Art des Fehlschlags.
    async fn execute_analyzer(
        &self,
        args: &[&str],
        path: &Path,
    ) -> Result<serde_json::Value, (Verdict, String)> {
        let mut child = self
            .command()
            .args(&args[..1])
            .arg(path)
            .args(&args[1..])
            .spawn()
            .map_err(|e| {
                (
                    Verdict::Ungueltig,
                    format!("StreamAnalyzer nicht startbar: {e}"),
                )
            })?;
        let (so, se) = (child.stdout.take(), child.stderr.take());
        let work = async {
            let (mut out, mut errs) = (Vec::new(), Vec::new());
            let read_out = async {
                if let Some(mut s) = so {
                    let _ = (&mut s).take(MAX_OUTPUT).read_to_end(&mut out).await;
                }
            };
            let read_err = async {
                if let Some(mut s) = se {
                    let _ = (&mut s).take(MAX_OUTPUT).read_to_end(&mut errs).await;
                }
            };
            tokio::join!(read_out, read_err);
            (child.wait().await, out, errs)
        };
        // Läuft die Zeit ab, wird `child` verworfen und der Prozess beendet (kill_on_drop)
        let Ok((status, out, errs)) = tokio::time::timeout(self.timeout, work).await else {
            return Err((
                Verdict::Zeit,
                format!("keine Antwort nach {} s", self.timeout.as_secs()),
            ));
        };
        let status = status.map_err(|e| (Verdict::Ungueltig, e.to_string()))?;
        let errs = String::from_utf8_lossy(&errs);
        // Panic in einem Nebenthread: der Prüfling endet trotzdem mit 0
        if let Some(l) = errs.lines().find(|l| l.contains("panicked at")) {
            return Err((Verdict::Absturz, l.trim().into()));
        }
        let last = errs
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim_start_matches("Error: ")
            .to_string();
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return Err((Verdict::Absturz, format!("Signal {sig}: {last}")));
        }
        match status.code() {
            Some(0) => serde_json::from_slice(&out)
                .map_err(|e| (Verdict::NichtErkannt, format!("Ausgabe kein JSON: {e}"))),
            // Rust beendet ein Programm nach einem Panic mit 101
            Some(101) => Err((Verdict::Absturz, format!("Panic: {last}"))),
            c if last.is_empty() => Err((Verdict::NichtErkannt, format!("Ende mit Code {c:?}"))),
            _ => Err((Verdict::NichtErkannt, last)),
        }
    }

    /// Belegt den Lauf; `None`, wenn schon einer läuft.
    fn begin(&self, user: &str, stage: u8) -> Option<Run> {
        let mut cur = lk(&self.current);
        if cur.as_ref().is_some_and(|r| r.ende_ms.is_none()) {
            return None;
        }
        let start = now_ms();
        let run = Run {
            id: start.to_string(),
            start_ms: start,
            stufe: stage,
            gesamt: self.cases(stage).len(),
            benutzer: user.into(),
            ..Default::default()
        };
        *cur = Some(run.clone());
        Some(run)
    }

    pub fn start(
        self: &Arc<Self>,
        user: &str,
        stage: u8,
        done: impl FnOnce(&Run) + Send + 'static,
    ) -> bool {
        let Some(run) = self.begin(user, stage) else {
            return false;
        };
        let me = self.clone();
        tokio::spawn(async move {
            let guard = Unfinished(me.clone(), run.id.clone());
            let run = me.execute(stage).await;
            drop(guard);
            done(&run);
        });
        true
    }

    /// Alle Testfälle abarbeiten (höchstens `jobs` gleichzeitig) und den Lauf speichern.
    async fn execute(self: &Arc<Self>, stage: u8) -> Run {
        let version = self.analyzer_version().await;
        self.update(|r| r.pruefling = version);
        let sem = Arc::new(tokio::sync::Semaphore::new(self.jobs));
        let mut set = tokio::task::JoinSet::new();
        for case in self.cases(stage).to_vec() {
            let (me, sem) = (self.clone(), sem.clone());
            set.spawn(async move {
                let _permit = sem.acquire_owned().await;
                let res = me.run_case(&case).await;
                me.update(|r| r.ergebnisse.push(res));
            });
        }
        while let Some(r) = set.join_next().await {
            if let Err(e) = r {
                tracing::error!("Testfall abgebrochen: {e}");
            }
        }
        let order: std::collections::HashMap<&str, usize> = self
            .cases(stage)
            .iter()
            .enumerate()
            .map(|(i, c)| (c.id.as_str(), i))
            .collect();
        self.update(|r| {
            r.ergebnisse
                .sort_by_key(|x| order.get(x.id.as_str()).copied());
            r.abgebrochen = r.ergebnisse.len() < r.gesamt;
            r.ende_ms = Some(now_ms());
        });
        let run = self.current().unwrap_or_default();
        if let Err(e) = self.store(&run) {
            tracing::error!("Lauf nicht gespeichert: {e:#}");
        }
        run
    }

    pub async fn run_once(self: &Arc<Self>, stage: u8) -> Run {
        self.begin("Kommandozeile", stage);
        self.execute(stage).await
    }

    fn update(&self, f: impl FnOnce(&mut Run)) {
        if let Some(r) = lk(&self.current).as_mut() {
            f(r)
        }
    }

    fn store(&self, run: &Run) -> Result<()> {
        crate::fsutil::save_json(&self.runs_dir.join(format!("{}.json", run.id)), run)
            .context("Lauf speichern")?;
        for id in self.run_ids().into_iter().skip(KEEP_RUNS) {
            let _ = std::fs::remove_file(self.runs_dir.join(format!("{id}.json")));
        }
        Ok(())
    }

    /// Gespeicherte Läufe, neueste zuerst
    pub fn run_ids(&self) -> Vec<String> {
        let mut ids: Vec<u64> = std::fs::read_dir(&self.runs_dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".json")?.parse().ok())
            .collect();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        ids.iter().map(u64::to_string).collect()
    }

    pub fn load(&self, id: &str) -> Option<Run> {
        // nur Ziffern: kein Weg aus dem Verzeichnis heraus
        let id: u64 = id.parse().ok()?;
        let data = std::fs::read(self.runs_dir.join(format!("{id}.json"))).ok()?;
        serde_json::from_slice(&data).ok()
    }
}

/// Bricht der Lauf durch einen Panic ab, darf er die App nicht dauerhaft auf „läuft“ sperren.
struct Unfinished(Arc<Runner>, String);

impl Drop for Unfinished {
    fn drop(&mut self) {
        let id = &self.1;
        self.0.update(|r| {
            if r.id == *id && r.ende_ms.is_none() {
                r.abgebrochen = true;
                r.ende_ms = Some(now_ms());
            }
        });
    }
}

fn file_sha256(p: &Path) -> std::io::Result<String> {
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// CSV für Excel: BOM, Semikolon, CRLF, Schutz vor Formeln (wie AV Pilot)
pub fn csv(run: &Run, cases: &[Case]) -> String {
    let f = |s: &str| {
        let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) {
            format!("'{s}")
        } else {
            s.to_string()
        };
        format!("\"{}\"", s.replace('"', "\"\""))
    };
    let mut o = String::from(
        "\u{feff}Format;Ergebnis;Erkannt;Meldung;Dauer ms;Datei;Herkunft;Quelle;Lizenz;Lizenzstatus\r\n",
    );
    for r in &run.ergebnisse {
        let Some(c) = cases.iter().find(|c| c.id == r.id) else {
            continue;
        };
        let verdict = serde_json::to_value(r.ergebnis).unwrap_or_default();
        let row = [
            f(&c.titel),
            f(verdict.as_str().unwrap_or("")),
            f(&r.erkannt),
            f(&r.meldung),
            r.ms.to_string(),
            f(&c.datei),
            f(&c.herkunft),
            f(&c.quelle),
            f(&c.lizenz),
            f(&c.lizenz_status),
        ];
        o.push_str(&row.join(";"));
        o.push_str("\r\n");
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn case(video: &[&str], audio: &[&str]) -> Case {
        let mut c = catalog(1).remove(0);
        c.video = video.iter().map(|s| s.to_string()).collect();
        c.audio = audio.iter().map(|s| s.to_string()).collect();
        c
    }

    #[test]
    fn catalog_is_consistent() {
        for stage in [1, 2] {
            let c = catalog(stage);
            let mut ids: Vec<_> = c.iter().map(|x| &x.id).collect();
            ids.sort();
            ids.dedup();
            assert_eq!(ids.len(), c.len(), "doppelte Kennung");
            for x in &c {
                assert!(
                    x.art == Kind::Robust || !x.video.is_empty() || !x.audio.is_empty(),
                    "{}",
                    x.id
                );
                assert!(!x.datei.starts_with('/') && !x.datei.contains(".."));
                assert_eq!(x.sha256.len(), 64);
                assert!(x.video.iter().chain(&x.audio).all(|s| *s == norm(s)));
                if x.mitgeliefert {
                    let p = Path::new(env!("CARGO_MANIFEST_DIR"))
                        .join("testdaten")
                        .join(&x.datei);
                    assert_eq!(file_sha256(&p).unwrap(), x.sha256, "{}", x.datei);
                }
            }
        }
    }

    #[test]
    fn judging() {
        let out = serde_json::json!({"streams":[
            {"kind":"video","codec":"h264","width":1280,"height":720},
            {"kind":"audio","codec":"pcm_alaw","channels":1}]});
        assert_eq!(
            judge(&case(&["h264"], &["pcmalaw"]), &out).0,
            Verdict::Bestanden
        );
        let (v, seen, msg) = judge(&case(&["hevc"], &[]), &out);
        assert_eq!(v, Verdict::Abweichung);
        assert_eq!(seen, "h264 1280×720 + pcm_alaw 1 Kan.");
        assert!(msg.contains("hevc"));
        let none = serde_json::json!({"streams":[{"kind":"video","codec":"none"}]});
        assert_eq!(judge(&case(&["vvc"], &[]), &none).0, Verdict::Abweichung);
    }

    #[test]
    fn stage_two_values() {
        let mut c = case(&["vp9"], &[]);
        c.soll = Target {
            breite: Some(320),
            bit: Some(10),
            ..Default::default()
        };
        let mut s = serde_json::json!({"kind":"video","codec":"vp9","width":320,"webcodec":"vp09.00.41.08"});
        let run = |c: &Case, s: &serde_json::Value| judge(c, &serde_json::json!({"streams":[s]}));
        let (v, _, m) = run(&c, &s);
        assert_eq!(v, Verdict::Abweichung);
        assert!(m.contains("erwartet 10, gemeldet 8 in der WebCodecs-Kennung"));
        s["bit_depth"] = 10.into();
        assert_eq!(run(&c, &s).0, Verdict::Bestanden);
        c.soll.variante = Some("HDR10+".into());
        let (v, _, m) = run(&c, &s);
        assert_eq!(
            (v, m.as_str()),
            (Verdict::Unvollstaendig, "nicht gemeldet: HDR10+")
        );
        s["hdr"] = "HDR10".into();
        assert_eq!(run(&c, &s).0, Verdict::Abweichung);
        s["hdr"] = "hdr10+".into();
        assert_eq!(run(&c, &s).0, Verdict::Bestanden);
        s["width"] = 0.into();
        assert_eq!(run(&c, &s).0, Verdict::Unvollstaendig);
        assert_eq!(webcodec_depth("hvc1.4.4.L93.B0"), None);
        assert_eq!(webcodec_depth("avc1.6E000D"), Some(10));
        assert_eq!(webcodec_depth("avc1.é"), None);
    }

    /// Prüflinge nachbilden: ok, Fehler, Panic, Signal, Hänger
    #[tokio::test]
    async fn verdicts_from_processes() {
        let dir = std::env::temp_dir().join(format!("st-run-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("x.bin"), b"x").unwrap();
        let mut c = case(&["h264"], &[]);
        c.datei = "x.bin".into();
        c.sha256 = file_sha256(&dir.join("x.bin")).unwrap();
        for (i, (body, want)) in [
            (
                r#"echo '{"streams":[{"kind":"video","codec":"h264"}]}'"#,
                Verdict::Bestanden,
            ),
            ("echo 'Error: kaputt' >&2; exit 1", Verdict::NichtErkannt),
            ("exit 101", Verdict::Absturz),
            (
                r#"echo "thread 'w' panicked at x.rs:1" >&2; echo '{}'"#,
                Verdict::Absturz,
            ),
            ("kill -SEGV $$", Verdict::Absturz),
            ("exec /bin/sleep 30", Verdict::Zeit),
            ("echo kein json", Verdict::NichtErkannt),
        ]
        .into_iter()
        .enumerate()
        {
            let bin = dir.join(format!("a{i}"));
            std::fs::write(&bin, format!("#!/bin/sh\n{body}\n")).unwrap();
            std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();
            let r = Runner::new(bin, vec![dir.clone()], &dir, Duration::from_secs(1), 1);
            assert_eq!(r.run_case(&c).await.ergebnis, want, "{body}");
            // Negativtest: saubere Ablehnung zählt als bestanden, Absturz und Hänger nicht
            let mut n = c.clone();
            n.art = Kind::Robust;
            let want = match want {
                Verdict::NichtErkannt => Verdict::Bestanden,
                w => w,
            };
            assert_eq!(r.run_case(&n).await.ergebnis, want, "robust: {body}");
        }
        let r = Runner::new(
            dir.join("fehlt"),
            vec![dir.clone()],
            &dir,
            Duration::from_secs(1),
            1,
        );
        assert_eq!(r.run_case(&c).await.ergebnis, Verdict::Ungueltig);
        c.sha256 = "0".repeat(64);
        assert_eq!(r.run_case(&c).await.ergebnis, Verdict::Ungueltig);
        c.datei = "gibtsnicht".into();
        assert_eq!(r.run_case(&c).await.ergebnis, Verdict::Uebersprungen);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn csv_is_safe() {
        let cases = catalog(1);
        let run = Run {
            ergebnisse: vec![CaseResult {
                id: cases[0].id.clone(),
                ergebnis: Verdict::Absturz,
                erkannt: "=1+1".into(),
                meldung: "a\"b;c".into(),
                ms: 5,
            }],
            ..Default::default()
        };
        let s = csv(&run, &cases);
        assert!(s.starts_with('\u{feff}'));
        assert!(s.contains("\"absturz\";\"'=1+1\";\"a\"\"b;c\";5;"));
    }
}
