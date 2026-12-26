//! Betrieb hinter einem Reverse Proxy und als App auf dem NETGEAR Align Controller
//! (verschlankt aus AV Pilot, `apphub.rs`).
//!
//! * Basis-Pfad: `X-Forwarded-Prefix`, sonst `BASE_PATH`, sonst `/apps/<APP_NAME>`.
//!   Anfragen werden mit und ohne Präfix angenommen; die Oberfläche nutzt relative Adressen.
//! * `APP_ID` gesetzt ⇒ Standard `TLS_MODE=off` (HTTPS übernimmt der Controller).
//! * `align-app.json` im Verzeichnis `ALIGN_HOST_DIR` (Standard `/align-host`).

use axum::extract::Request;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::path::{Path, PathBuf};

pub fn is_app() -> bool {
    std::env::var("APP_ID").is_ok_and(|v| !v.trim().is_empty())
}

/// `/a/b` ohne Schrägstrich am Ende, `""` für keinen; Ungültiges ergibt `None`.
pub fn normalize_prefix(raw: &str) -> Option<String> {
    let p = raw.trim().trim_end_matches('/');
    if p.is_empty() {
        return Some(String::new());
    }
    let ok = p.starts_with('/')
        && p.len() <= 128
        && !p.contains("//")
        && !p.split('/').any(|s| s == "." || s == "..")
        && p.chars()
            .all(|c| c.is_ascii_alphanumeric() || "/-._~".contains(c));
    ok.then(|| p.to_string())
}

pub fn base_path() -> String {
    if let Some(p) = std::env::var("BASE_PATH")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .and_then(|v| normalize_prefix(&v))
    {
        return p;
    }
    std::env::var("APP_NAME")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .and_then(|n| normalize_prefix(&format!("/apps/{}", n.trim())))
        .unwrap_or_default()
}

fn forwarded(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-forwarded-prefix")
        .and_then(|v| v.to_str().ok())
        .and_then(normalize_prefix)
        .filter(|p| !p.is_empty())
}

/// Vor dem Routing: Präfix abschneiden; der nackte Präfix wird auf `<präfix>/` umgeleitet,
/// damit die relativen Adressen der Oberfläche stimmen.
pub async fn strip_prefix(mut req: Request, next: Next) -> Response {
    for p in [forwarded(req.headers()), Some(base_path())]
        .into_iter()
        .flatten()
        .filter(|p| !p.is_empty())
    {
        let path = req.uri().path();
        if path == p {
            let mut r = StatusCode::PERMANENT_REDIRECT.into_response();
            if let Ok(v) = HeaderValue::from_str(&format!("{p}/")) {
                r.headers_mut().insert(header::LOCATION, v);
            }
            return r;
        }
        let Some(rest) = path.strip_prefix(&p).filter(|r| r.starts_with('/')) else {
            continue;
        };
        let pq = match req.uri().query() {
            Some(q) => format!("{rest}?{q}"),
            None => rest.to_string(),
        };
        let mut parts = req.uri().clone().into_parts();
        if let Ok(v) = pq.parse() {
            parts.path_and_query = Some(v);
            if let Ok(u) = Uri::from_parts(parts) {
                *req.uri_mut() = u;
            }
        }
        break;
    }
    next.run(req).await
}

/// JJJJ-MM-TTThh:mm:ss.mmmZ aus Unix-Millisekunden (Kalenderrechnung nach Howard Hinnant)
pub fn iso_ms(ms: u64) -> String {
    let (days, rem) = ((ms / 86_400_000) as i64, ms % 86_400_000);
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3_600_000,
        rem / 60_000 % 60,
        rem / 1000 % 60,
        rem % 1000
    )
}

fn align_dir() -> PathBuf {
    std::env::var("ALIGN_HOST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/align-host"))
}

/// Schreibt `align-app.json`, wenn das Verzeichnis existiert (nur auf dem Align Controller).
pub fn write_align_info(tls: bool, default_user: Option<String>, last_run: Option<String>) {
    let dir = align_dir();
    if !dir.is_dir() {
        return;
    }
    if let Err(e) = write_to(&dir, tls, default_user, last_run) {
        tracing::warn!("{}/align-app.json nicht schreibbar: {e}", dir.display());
    }
}

fn write_to(
    dir: &Path,
    tls: bool,
    default_user: Option<String>,
    last_run: Option<String>,
) -> std::io::Result<()> {
    let v = serde_json::json!({
        "APP_NAME": std::env::var("APP_NAME").unwrap_or_else(|_| "streamtest".into()),
        "APP_ID": std::env::var("APP_ID").unwrap_or_default(),
        "CREATED_AT": iso_ms(crate::runner::now_ms()),
        "APP_VERSION": env!("CARGO_PKG_VERSION"),
        "WEB_PATH": format!("{}/", base_path()),
        "WEB_TLS": if tls { "https" } else { "off" },
        "FIRST_LOGIN": match default_user {
            Some(u) => format!("{u} / {} (Passwortwechsel wird erzwungen)", crate::auth::DEFAULT_PASSWORD),
            None => "Standardpasswort bereits geändert – mit eigenem Konto anmelden".into(),
        },
        "LAST_TEST": last_run.unwrap_or_else(|| "noch kein Testlauf".into()),
    });
    let tmp = dir.join(".align-app.json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&v)?)?;
    std::fs::rename(tmp, dir.join("align-app.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes() {
        assert_eq!(
            normalize_prefix("/apps/streamtest/").as_deref(),
            Some("/apps/streamtest")
        );
        assert_eq!(normalize_prefix("/").as_deref(), Some(""));
        for bad in ["apps", "/a/../b", "//evil.example", "/a\"><script>"] {
            assert_eq!(normalize_prefix(bad), None, "{bad}");
        }
    }

    #[test]
    fn timestamps() {
        assert_eq!(iso_ms(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso_ms(1_709_210_096_007), "2024-02-29T12:34:56.007Z");
    }

    #[test]
    fn align_file_has_required_keys() {
        let d = std::env::temp_dir().join(format!("st-align-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        write_to(&d, false, Some("admin".into()), Some("3/3".into())).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(d.join("align-app.json")).unwrap()).unwrap();
        for k in ["APP_NAME", "APP_ID", "CREATED_AT", "LAST_TEST"] {
            assert!(v[k].is_string(), "{k} fehlt");
        }
        let _ = std::fs::remove_dir_all(d);
    }
}
