//! Weboberfläche und API. Alle Endpunkte unter `/api/` verlangen eine Anmeldung, außer
//! Anmeldung und Status selbst.

use crate::auth::{Auth, Who};
use crate::runner::{self, Run, Runner, Verdict};
use crate::{apphub, tls};
use axum::body::Body;
use axum::extract::{Path, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, Response, StatusCode};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use include_dir::{include_dir, Dir};
use serde::Deserialize;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tower::Layer;

static STATIC: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/static");
const COOKIE: &str = "streamtest_session";

pub struct App {
    pub auth: Auth,
    pub runner: Arc<Runner>,
    pub tls: bool,
}

fn err(code: StatusCode, e: &str) -> Response<Body> {
    (code, Json(serde_json::json!({ "error": e }))).into_response()
}

fn token_from(h: &HeaderMap) -> Option<String> {
    h.get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|c| {
            let (k, v) = c.trim().split_once('=')?;
            (k == COOKIE).then(|| v.to_string())
        })
}

fn header_str<'a>(h: &'a HeaderMap, name: &str) -> Option<&'a str> {
    h.get(name).and_then(|v| v.to_str().ok())
}

/// Schreibende Anfragen nur von der eigenen Seite. Hinter einem Proxy kann der Host-Kopf
/// ein anderer sein, deshalb zählen auch `Sec-Fetch-Site` (setzt nur der Browser) und
/// `X-Forwarded-Host`.
fn same_site(h: &HeaderMap, authority: Option<&str>) -> bool {
    if let Some(s) = header_str(h, "sec-fetch-site") {
        return matches!(s, "same-origin" | "none");
    }
    let Some(origin) = header_str(h, "origin") else {
        return true; // kein Browser
    };
    let o = origin.split_once("://").map_or("", |x| x.1);
    [
        header_str(h, "host"),
        header_str(h, "x-forwarded-host"),
        authority,
    ]
    .into_iter()
    .flatten()
    .any(|x| x.eq_ignore_ascii_case(o))
}

async fn guard(State(st): State<Arc<App>>, mut req: Request, next: Next) -> Response<Body> {
    let path = req.uri().path().to_string();
    let write = !matches!(*req.method(), Method::GET | Method::HEAD);
    let authority = req.uri().authority().map(|a| a.to_string());
    let mut r = if write && !same_site(req.headers(), authority.as_deref()) {
        err(StatusCode::FORBIDDEN, "bad_origin")
    } else if path.starts_with("/api/")
        && !matches!(path.as_str(), "/api/auth/login" | "/api/auth/status")
    {
        match token_from(req.headers()).and_then(|t| st.auth.who(&t)) {
            None => err(StatusCode::UNAUTHORIZED, "not_logged_in"),
            Some(w)
                if w.must_change_password
                    && !matches!(path.as_str(), "/api/auth/password" | "/api/auth/logout") =>
            {
                err(StatusCode::FORBIDDEN, "password_change_required")
            }
            Some(w) => {
                req.extensions_mut().insert(w);
                next.run(req).await
            }
        }
    } else {
        next.run(req).await
    };
    let h = r.headers_mut();
    for (k, v) in [
        (
            header::CONTENT_SECURITY_POLICY,
            "default-src 'none'; img-src 'self'; connect-src 'self'; script-src 'self'; style-src 'self'; frame-ancestors 'self'; base-uri 'none'; form-action 'self'",
        ),
        (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
        (header::REFERRER_POLICY, "no-referrer"),
        (header::X_FRAME_OPTIONS, "SAMEORIGIN"),
    ] {
        h.insert(k, HeaderValue::from_static(v));
    }
    if path.starts_with("/api/") {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    r
}

fn asset(path: &str) -> Response<Body> {
    let Some(f) = STATIC.get_file(path) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let mime = match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };
    (
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        f.contents(),
    )
        .into_response()
}

fn cookie(st: &App, h: &HeaderMap, value: &str, delete: bool) -> Option<HeaderValue> {
    // Hinter dem Controller endet HTTPS am Proxy
    let secure = st.tls || header_str(h, "x-forwarded-proto") == Some("https");
    HeaderValue::from_str(&format!(
        "{COOKIE}={value}; Path=/; HttpOnly; SameSite=Strict{}{}",
        if secure { "; Secure" } else { "" },
        if delete { "; Max-Age=0" } else { "" }
    ))
    .ok()
}

#[derive(Deserialize)]
struct LoginBody {
    username: String,
    password: String,
}

async fn login(
    State(st): State<Arc<App>>,
    headers: HeaderMap,
    Json(b): Json<LoginBody>,
) -> Response<Body> {
    let s = st.clone();
    match tokio::task::spawn_blocking(move || s.auth.login(&b.username, &b.password)).await {
        Ok(Ok(token)) => {
            let mut r = Json(serde_json::json!({ "user": st.auth.who(&token) })).into_response();
            if let Some(v) = cookie(&st, &headers, &token, false) {
                r.headers_mut().insert(header::SET_COOKIE, v);
            }
            r
        }
        Ok(Err(e)) => err(StatusCode::UNAUTHORIZED, &e.to_string()),
        Err(_) => err(StatusCode::INTERNAL_SERVER_ERROR, "internal"),
    }
}

async fn logout(State(st): State<Arc<App>>, headers: HeaderMap) -> Response<Body> {
    if let Some(t) = token_from(&headers) {
        st.auth.logout(&t);
    }
    let mut r = Json(serde_json::json!({ "ok": true })).into_response();
    if let Some(v) = cookie(&st, &headers, "", true) {
        r.headers_mut().insert(header::SET_COOKIE, v);
    }
    r
}

async fn status(State(st): State<Arc<App>>, headers: HeaderMap) -> Json<serde_json::Value> {
    let who = token_from(&headers).and_then(|t| st.auth.who(&t));
    Json(serde_json::json!({ "user": who, "version": env!("CARGO_PKG_VERSION") }))
}

#[derive(Deserialize)]
struct PwBody {
    old: String,
    new: String,
}

async fn password(
    State(st): State<Arc<App>>,
    headers: HeaderMap,
    Json(b): Json<PwBody>,
) -> Response<Body> {
    let Some(token) = token_from(&headers) else {
        return err(StatusCode::UNAUTHORIZED, "not_logged_in");
    };
    let s = st.clone();
    match tokio::task::spawn_blocking(move || s.auth.change_password(&token, &b.old, &b.new)).await
    {
        Ok(Ok(())) => {
            align(&st, latest(&st.runner).as_ref());
            Json(serde_json::json!({ "ok": true })).into_response()
        }
        Ok(Err(e)) => err(StatusCode::BAD_REQUEST, &e.to_string()),
        Err(_) => err(StatusCode::INTERNAL_SERVER_ERROR, "internal"),
    }
}

#[derive(Deserialize)]
struct Stage {
    #[serde(default = "one")]
    stufe: u8,
}

fn one() -> u8 {
    1
}

async fn tests(State(st): State<Arc<App>>, Query(q): Query<Stage>) -> Json<serde_json::Value> {
    let list: Vec<_> = st
        .runner
        .cases(q.stufe)
        .iter()
        .map(|c| {
            let mut v = serde_json::to_value(c).unwrap_or_default();
            v["vorhanden"] = st.runner.locate(c).is_some().into();
            v
        })
        .collect();
    Json(serde_json::json!({
        "pruefling": st.runner.analyzer_version().await,
        "faelle": list,
    }))
}

async fn start(
    State(st): State<Arc<App>>,
    axum::Extension(who): axum::Extension<Who>,
    Json(q): Json<Stage>,
) -> Response<Body> {
    if !matches!(q.stufe, 1 | 2) {
        return err(StatusCode::BAD_REQUEST, "unknown_stage");
    }
    let s = st.clone();
    let started = st.runner.start(&who.name, q.stufe, move |run| {
        tracing::info!("Stufe {} beendet: {}", run.stufe, run.summary());
        align(&s, Some(run));
    });
    if started {
        tracing::info!("Stufe {} gestartet von {}", q.stufe, who.name);
        StatusCode::ACCEPTED.into_response()
    } else {
        err(StatusCode::CONFLICT, "already_running")
    }
}

fn brief(r: &Run) -> serde_json::Value {
    serde_json::json!({
        "id": r.id, "stufe": r.stufe, "start_ms": r.start_ms, "ende_ms": r.ende_ms, "pruefling": r.pruefling,
        "benutzer": r.benutzer, "abgebrochen": r.abgebrochen, "geprueft": r.tested(),
        "bestanden": r.count(Verdict::Bestanden),
    })
}

async fn runs(State(st): State<Arc<App>>) -> Json<Vec<serde_json::Value>> {
    let list = tokio::task::spawn_blocking(move || {
        let r = &st.runner;
        r.run_ids()
            .iter()
            .filter_map(|i| r.load(i))
            .map(|x| brief(&x))
            .collect()
    });
    Json(list.await.unwrap_or_default())
}

fn find(st: &App, id: &str) -> Option<Run> {
    match id {
        "aktuell" => st.runner.current().or_else(|| latest(&st.runner)),
        _ => st.runner.load(id),
    }
}

async fn run_json(State(st): State<Arc<App>>, Path(id): Path<String>) -> Response<Body> {
    match find(&st, &id) {
        Some(r) => Json(r).into_response(),
        // noch kein Lauf: kein Fehler
        None if id == "aktuell" => Json(serde_json::Value::Null).into_response(),
        None => err(StatusCode::NOT_FOUND, "not_found"),
    }
}

async fn run_csv(State(st): State<Arc<App>>, Path(id): Path<String>) -> Response<Body> {
    let Some(r) = find(&st, &id) else {
        return err(StatusCode::NOT_FOUND, "not_found");
    };
    (
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"streamtest-{}.csv\"", r.id),
            ),
        ],
        runner::csv(&r, st.runner.cases(r.stufe)),
    )
        .into_response()
}

fn latest(r: &Runner) -> Option<Run> {
    r.run_ids().first().and_then(|i| r.load(i))
}

fn align(st: &App, run: Option<&Run>) {
    let last = run.map(|r| {
        format!(
            "Stufe {}: {} ({})",
            r.stufe,
            r.summary(),
            apphub::iso_ms(r.start_ms)
        )
    });
    apphub::write_align_info(st.tls, st.auth.default_login_user(), last);
}

fn router(st: Arc<App>) -> Router {
    Router::new()
        .route("/", get(|| async { asset("index.html") }))
        .route(
            "/static/{*path}",
            get(|Path(p): Path<String>| async move { asset(&p) }),
        )
        .route("/health", get(|| async { "ok" }))
        .route("/api/auth/login", post(login))
        .route("/api/auth/logout", post(logout))
        .route("/api/auth/status", get(status))
        .route("/api/auth/password", post(password))
        .route("/api/tests", get(tests))
        .route("/api/runs", get(runs).post(start))
        .route("/api/runs/{id}", get(run_json))
        .route("/api/runs/{id}/csv", get(run_csv))
        .layer(axum::extract::DefaultBodyLimit::max(16 * 1024))
        .layer(middleware::from_fn_with_state(st.clone(), guard))
        .with_state(st)
}

pub struct Opts {
    pub listen: SocketAddr,
    pub data_dir: PathBuf,
    pub tls: bool,
    pub tls_cert: Option<PathBuf>,
    pub tls_key: Option<PathBuf>,
    pub runner: Arc<Runner>,
}

/// PID 1 im Container: SIGTERM muss selbst behandelt werden (Erkenntnis aus AV Pilot).
async fn shutdown_signal() {
    use tokio::signal::unix::{signal, SignalKind};
    match signal(SignalKind::terminate()) {
        Ok(mut term) => {
            tokio::select! { _ = term.recv() => {}, _ = tokio::signal::ctrl_c() => {} }
        }
        Err(_) => {
            let _ = tokio::signal::ctrl_c().await;
        }
    }
    tracing::info!("Beenden angefordert");
}

pub async fn run(o: Opts) -> anyhow::Result<()> {
    std::fs::create_dir_all(&o.data_dir)?;
    let st = Arc::new(App {
        auth: Auth::load(&o.data_dir)?,
        runner: o.runner,
        tls: o.tls,
    });
    align(&st, latest(&st.runner).as_ref());
    let found = st
        .runner
        .cases(2)
        .iter()
        .filter(|c| st.runner.locate(c).is_some())
        .count();
    tracing::info!(
        "Prüfling: {}, Testdateien: {found} von {}",
        st.runner.analyzer_version().await,
        st.runner.cases(2).len()
    );
    let svc = middleware::from_fn(apphub::strip_prefix).layer(router(st));
    // Äußerer Router ohne Routen: der Präfix fällt weg, bevor der innere Router zuordnet
    let make = Router::new().fallback_service(svc).into_make_service();
    let handle = axum_server::Handle::new();
    let h = handle.clone();
    tokio::spawn(async move {
        shutdown_signal().await;
        h.graceful_shutdown(Some(std::time::Duration::from_secs(5)));
    });
    let scheme = if o.tls { "https" } else { "http" };
    tracing::info!(
        "StreamTest bereit: {scheme}://{}{}/",
        o.listen,
        apphub::base_path()
    );
    if o.tls {
        let (cert, key) = tls::material(&o.data_dir, o.tls_cert.as_deref(), o.tls_key.as_deref())?;
        let cfg = axum_server::tls_rustls::RustlsConfig::from_pem(cert, key).await?;
        axum_server::bind_rustls(o.listen, cfg)
            .handle(handle)
            .serve(make)
            .await?;
    } else {
        axum_server::bind(o.listen)
            .handle(handle)
            .serve(make)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origin_rules() {
        let h = |l: &[(&'static str, &'static str)]| {
            let mut m = HeaderMap::new();
            for (k, v) in l {
                m.insert(*k, HeaderValue::from_static(v));
            }
            m
        };
        assert!(same_site(&h(&[]), None));
        assert!(same_site(
            &h(&[("origin", "https://a:8080"), ("host", "a:8080")]),
            None
        ));
        assert!(!same_site(
            &h(&[("origin", "https://evil"), ("host", "a")]),
            None
        ));
        // Proxy mit anderem Host-Kopf: der Browser bestätigt die eigene Herkunft
        assert!(same_site(
            &h(&[
                ("origin", "https://align"),
                ("host", "10.0.0.1:8080"),
                ("sec-fetch-site", "same-origin")
            ]),
            None
        ));
        assert!(!same_site(
            &h(&[
                ("origin", "https://a"),
                ("host", "a"),
                ("sec-fetch-site", "cross-site")
            ]),
            None
        ));
    }
}
