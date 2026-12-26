//! Schnelltest: startet den Prüfling (`stream-analyzer probe <datei>`) für jeden Testfall als
//! eigenen Prozess. Ein Absturz oder Hänger trifft damit nur diesen Testfall, nie die App.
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
    pub url: String,
    pub sha256: String,
    pub groesse: u64,
}

pub fn catalog() -> Vec<Case> {
    serde_json::from_str(include_str!("../tests/schnelltest.json")).expect("Testkatalog ist gültig")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Bestanden,
    /// Datei gelesen, aber Codec fehlt oder ist ein anderer
    Abweichung,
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
    pub start_ms: u64,
    pub ende_ms: Option<u64>,
    pub abgebrochen: bool,
    pub pruefling: String,
    pub gesamt: usize,
    pub benutzer: String,
    pub ergebnisse: Vec<CaseResult>,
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

/// Vergleicht die Ausgabe des Prüflings mit dem Sollwert.
pub fn judge(case: &Case, out: &serde_json::Value) -> (Verdict, String, String) {
    let empty = Vec::new();
    let streams = out["streams"].as_array().unwrap_or(&empty);
    let seen = describe(streams);
    let mut missing = Vec::new();
    for (kind, label, want) in [
        ("video", "Video", &case.video),
        ("audio", "Audio", &case.audio),
    ] {
        let hit = want.is_empty()
            || streams.iter().any(|s| {
                s["kind"] == kind && want.contains(&norm(s["codec"].as_str().unwrap_or("")))
            });
        if !hit {
            missing.push(format!("{label}: erwartet {}", want.join(" oder ")));
        }
    }
    if missing.is_empty() {
        (Verdict::Bestanden, seen, String::new())
    } else {
        (Verdict::Abweichung, seen, missing.join("; "))
    }
}

pub struct Runner {
    pub analyzer: PathBuf,
    pub dirs: Vec<PathBuf>,
    pub runs_dir: PathBuf,
    pub timeout: Duration,
    pub jobs: usize,
    pub cases: Vec<Case>,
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
            cases: catalog(),
            current: Mutex::new(None),
        }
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
            Ok(Ok(o)) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().into(),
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
        let (p, want) = (path.clone(), case.sha256.clone());
        let intact = tokio::task::spawn_blocking(move || file_sha256(&p).is_ok_and(|h| h == want));
        if !intact.await.unwrap_or(false) {
            return (
                Verdict::Ungueltig,
                none(),
                "Testdatei beschädigt oder verändert (SHA-256)".into(),
            );
        }
        let mut child = match self.command().arg("probe").arg(&path).spawn() {
            Ok(c) => c,
            Err(e) => {
                return (
                    Verdict::Ungueltig,
                    none(),
                    format!("StreamAnalyzer nicht startbar: {e}"),
                )
            }
        };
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
            return (
                Verdict::Zeit,
                none(),
                format!("keine Antwort nach {} s", self.timeout.as_secs()),
            );
        };
        let status = match status {
            Ok(s) => s,
            Err(e) => return (Verdict::Ungueltig, none(), e.to_string()),
        };
        let errs = String::from_utf8_lossy(&errs);
        let last = errs
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("")
            .trim_start_matches("Error: ")
            .to_string();
        use std::os::unix::process::ExitStatusExt;
        if let Some(sig) = status.signal() {
            return (Verdict::Absturz, none(), format!("Signal {sig}: {last}"));
        }
        match status.code() {
            Some(0) => match serde_json::from_slice(&out) {
                Ok(v) => judge(case, &v),
                Err(e) => (
                    Verdict::NichtErkannt,
                    none(),
                    format!("Ausgabe kein JSON: {e}"),
                ),
            },
            // Rust beendet ein Programm nach einem Panic mit 101
            Some(101) => (Verdict::Absturz, none(), format!("Panic: {last}")),
            c => (
                Verdict::NichtErkannt,
                none(),
                if last.is_empty() {
                    format!("Ende mit Code {c:?}")
                } else {
                    last
                },
            ),
        }
    }

    /// Belegt den Lauf; `None`, wenn schon einer läuft.
    fn begin(&self, user: &str) -> Option<Run> {
        let mut cur = lk(&self.current);
        if cur.as_ref().is_some_and(|r| r.ende_ms.is_none()) {
            return None;
        }
        let start = now_ms();
        let run = Run {
            id: start.to_string(),
            start_ms: start,
            gesamt: self.cases.len(),
            benutzer: user.into(),
            ..Default::default()
        };
        *cur = Some(run.clone());
        Some(run)
    }

    pub fn start(self: &Arc<Self>, user: &str, done: impl FnOnce(&Run) + Send + 'static) -> bool {
        let Some(run) = self.begin(user) else {
            return false;
        };
        let me = self.clone();
        tokio::spawn(async move {
            let guard = Unfinished(me.clone(), run.id.clone());
            let run = me.execute().await;
            drop(guard);
            done(&run);
        });
        true
    }

    /// Alle Testfälle abarbeiten (höchstens `jobs` gleichzeitig) und den Lauf speichern.
    async fn execute(self: &Arc<Self>) -> Run {
        let version = self.analyzer_version().await;
        self.update(|r| r.pruefling = version);
        let sem = Arc::new(tokio::sync::Semaphore::new(self.jobs));
        let mut set = tokio::task::JoinSet::new();
        for case in self.cases.clone() {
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
        let order: Vec<&str> = self.cases.iter().map(|c| c.id.as_str()).collect();
        self.update(|r| {
            r.ergebnisse
                .sort_by_key(|x| order.iter().position(|o| *o == x.id));
            r.abgebrochen = r.ergebnisse.len() < r.gesamt;
            r.ende_ms = Some(now_ms());
        });
        let run = self.current().unwrap_or_default();
        if let Err(e) = self.store(&run) {
            tracing::error!("Lauf nicht gespeichert: {e:#}");
        }
        run
    }

    pub async fn run_once(self: &Arc<Self>) -> Run {
        self.begin("Kommandozeile");
        self.execute().await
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
        "\u{feff}Format;Ergebnis;Erkannt;Meldung;Dauer ms;Datei;Herkunft;Quelle;Lizenz\r\n",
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
        let mut c = catalog().remove(0);
        c.video = video.iter().map(|s| s.to_string()).collect();
        c.audio = audio.iter().map(|s| s.to_string()).collect();
        c
    }

    #[test]
    fn catalog_is_consistent() {
        let c = catalog();
        let mut ids: Vec<_> = c.iter().map(|x| &x.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), c.len(), "doppelte Kennung");
        for x in &c {
            assert!(!x.video.is_empty() || !x.audio.is_empty(), "{}", x.id);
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
        let cases = catalog();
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
