//! StreamTest – Schnelltest für den StreamAnalyzer (GPL-3.0-or-later).
//!
//! Stufe 1 prüft mit einer Datei je Standard, ob der StreamAnalyzer das Format erkennt und ob
//! dabei etwas abstürzt oder hängt. Stufe 2 vergleicht Auflösung, Bittiefe, Abtastrate, Kanäle
//! und Varianten mit Sollwerten und prüft fehlerhafte Dateien. Aufbau nach AV Pilot und StreamAnalyzer.

mod apphub;
mod auth;
mod fsutil;
mod health;
mod runner;
mod server;
mod sync;
mod tls;

use anyhow::Result;
use clap::{Args, Parser, Subcommand};
use runner::{Runner, Verdict};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "streamtest",
    version,
    about = "Schnelltest für den StreamAnalyzer"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Args)]
struct Common {
    /// Programm des StreamAnalyzers
    #[arg(long, env = "ANALYZER", default_value = "stream-analyzer")]
    analyzer: PathBuf,
    /// Verzeichnisse mit Testdateien (kommagetrennt, das erste mit der Datei gewinnt)
    #[arg(
        long,
        env = "TEST_DIRS",
        value_delimiter = ',',
        default_value = "testdaten"
    )]
    test_dirs: Vec<PathBuf>,
    #[arg(long, env = "DATA_DIR", default_value = "./data")]
    data_dir: PathBuf,
    /// Höchstdauer je Testdatei in Sekunden
    #[arg(long, env = "TEST_TIMEOUT", default_value_t = 30, value_parser = clap::value_parser!(u64).range(1..=600))]
    timeout: u64,
    /// Gleichzeitige Prüfungen
    #[arg(long, env = "TEST_JOBS", default_value_t = 2)]
    jobs: usize,
}

impl Common {
    fn runner(self) -> (Arc<Runner>, PathBuf) {
        let r = Runner::new(
            self.analyzer,
            self.test_dirs,
            &self.data_dir,
            Duration::from_secs(self.timeout),
            self.jobs,
        );
        (Arc::new(r), self.data_dir)
    }
}

#[derive(Args)]
struct Net {
    #[arg(long, env = "PORT", default_value_t = 8080)]
    port: u16,
    /// https oder off (Standard: https; als App auf dem Align Controller off)
    #[arg(long, env = "TLS_MODE")]
    tls_mode: Option<String>,
}

impl Net {
    fn tls(&self) -> bool {
        match self.tls_mode.as_deref().map(str::trim) {
            Some(m) if !m.is_empty() => m != "off",
            _ => !apphub::is_app(),
        }
    }
    fn addr(&self) -> SocketAddr {
        SocketAddr::from(([0, 0, 0, 0], self.port))
    }
}

#[derive(Subcommand)]
enum Cmd {
    /// Weboberfläche starten
    Serve {
        #[command(flatten)]
        net: Net,
        #[arg(long, env = "TLS_CERT")]
        tls_cert: Option<PathBuf>,
        #[arg(long, env = "TLS_KEY")]
        tls_key: Option<PathBuf>,
        #[command(flatten)]
        common: Common,
    },
    /// Test einmal ausführen (für CI). Exit 1 bei Absturz oder Zeitüberschreitung
    Run {
        /// 1 = Schnelltest, 2 = Volltest mit Sollwerten und fehlerhaften Dateien
        #[arg(long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=2))]
        stufe: u8,
        #[arg(long)]
        json: bool,
        /// auch nicht erkannte Formate, Abweichungen und fehlende Dateien als Fehler werten
        #[arg(long)]
        strict: bool,
        #[command(flatten)]
        common: Common,
    },
    /// Statusprüfung für Docker: Exit 0, wenn /health "ok" liefert
    Healthcheck {
        #[command(flatten)]
        net: Net,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .with_writer(std::io::stderr)
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
        .init();
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    match Cli::parse().cmd {
        Cmd::Serve {
            net,
            tls_cert,
            tls_key,
            common,
        } => {
            let (runner, data_dir) = common.runner();
            server::run(server::Opts {
                listen: net.addr(),
                data_dir,
                tls: net.tls(),
                tls_cert,
                tls_key,
                runner,
            })
            .await
        }
        Cmd::Run {
            stufe,
            json,
            strict,
            common,
        } => {
            let (runner, _) = common.runner();
            let run = runner.run_once(stufe).await;
            if json {
                println!("{}", serde_json::to_string_pretty(&run)?);
            } else {
                println!("Prüfling: {}", run.pruefling);
                for r in &run.ergebnisse {
                    let title = runner
                        .cases(stufe)
                        .iter()
                        .find(|c| c.id == r.id)
                        .map_or("", |c| c.titel.as_str());
                    let v = serde_json::to_value(r.ergebnis)?;
                    println!(
                        "{:<14} {:<30} {} {}",
                        v.as_str().unwrap_or(""),
                        title,
                        r.erkannt,
                        r.meldung
                    );
                }
                println!("{}", run.summary());
            }
            let crash = run.count(Verdict::Absturz) + run.count(Verdict::Zeit);
            let ok = crash == 0
                && run.tested() > 0
                && !run.abgebrochen
                && (!strict || run.count(Verdict::Bestanden) == run.gesamt);
            std::process::exit(i32::from(!ok))
        }
        Cmd::Healthcheck { net } => {
            if let Err(e) = health::check(net.addr(), net.tls()) {
                eprintln!("unhealthy: {e:#}");
                std::process::exit(1);
            }
            Ok(())
        }
    }
}
