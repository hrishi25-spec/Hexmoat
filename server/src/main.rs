//! Security Hub process entry point. Configuration, shared handles and
//! graceful shutdown live here. HTTP policy and handlers live in routes.

mod routes;

use std::net::SocketAddr;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use routes::build_router;
use vulnwatch_core::{db, kev, Client, SqlitePool};

// ---------------------------------------------------------------------
// Configuration
// ---------------------------------------------------------------------

struct Config {
    database_url: String,
    /// Human-readable absolute path (or "in-memory database") for logs.
    resolved_db_path: String,
    bind_addr: SocketAddr,
}

impl Config {
    /// Read `.env` values (already loaded by dotenvy in `main`) with
    /// local defaults: `DATABASE_URL=sqlite://vulnwatch.db`,
    /// `BIND_ADDR=127.0.0.1:3000`.
    fn from_env() -> Result<Self, String> {
        let database_url =
            std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://vulnwatch.db".to_string());
        let bind_raw = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
        let bind_addr: SocketAddr = bind_raw
            .parse()
            .map_err(|e| format!("invalid BIND_ADDR '{bind_raw}': {e}"))?;
        Ok(Config {
            resolved_db_path: resolved_db_path(&database_url),
            database_url,
            bind_addr,
        })
    }
}

/// The database path a `sqlite:` URL points at, made absolute for
/// the startup log (so "which file did it open?" is never a guessing
/// game). Handles `sqlite://rel.db`, `sqlite:///abs.db`, `sqlite:rel.db`,
/// and drops any `?mode=...` query part.
fn resolved_db_path(database_url: &str) -> String {
    if database_url == "sqlite::memory:" {
        return "in-memory database".to_string();
    }
    let after_scheme = database_url
        .strip_prefix("sqlite://")
        .or_else(|| database_url.strip_prefix("sqlite:"))
        .unwrap_or(database_url);
    let file_part = after_scheme.split('?').next().unwrap_or(after_scheme);
    let path = Path::new(file_part);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .unwrap_or_else(|_| Path::new(".").to_path_buf())
            .join(path)
    };
    absolute.display().to_string()
}

// ---------------------------------------------------------------------
// Shared state
// ---------------------------------------------------------------------

/// Everything handlers share. `Clone` is cheap: the pool, the HTTP
/// client, and the `Arc` are all internally reference-counted
/// handles to shared objects. The sync lock MUST be shared this way
/// — cloning a bare Mutex would create a separate lock per clone
/// and the "one sync at a time" guarantee would evaporate. This is
/// also a `tokio::sync::Mutex` (async-aware): a `std` mutex held
/// across `.await` would block the executor thread.
#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
    client: Client,
    sync_lock: Arc<tokio::sync::Mutex<()>>,
}

// ---------------------------------------------------------------------
// Startup
// ---------------------------------------------------------------------

/// F-12: resolve when the process gets SIGINT (Ctrl+C) or SIGTERM
/// (e.g. `stop.sh`, systemd), so `axum::serve` stops accepting new
/// connections and lets in-flight handlers finish instead of the
/// process dying mid-request.
async fn shutdown_signal() {
    // R-01: no expect() in production code (README contract). A failed
    // handler registration must neither panic nor resolve the select!
    // early — that branch just never fires (pending forever).
    let ctrl_c = async {
        match tokio::signal::ctrl_c().await {
            Ok(()) => tracing::info!("shutdown signal (Ctrl+C) received"),
            Err(e) => {
                tracing::warn!(error = %e, "failed to install Ctrl+C handler; ignoring SIGINT");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut stream) => {
                if stream.recv().await.is_some() {
                    tracing::info!("shutdown signal (SIGTERM) received");
                } else {
                    std::future::pending::<()>().await;
                }
            }
            Err(e) => {
                tracing::warn!(error = %e, "failed to install SIGTERM handler; ignoring SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {}
        () = terminate => {}
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    // Load .env if present (missing file is normal — env vars or
    // defaults take over), THEN start logging so RUST_LOG applies.
    let _ = dotenvy::dotenv();
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(e) => {
            tracing::error!(error = %e, "invalid configuration");
            return ExitCode::FAILURE;
        }
    };

    let pool = match db::connect(&config.database_url, 8).await {
        Ok(pool) => pool,
        Err(e) => {
            tracing::error!(database = %config.resolved_db_path, error = %e, "database connect failed");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = db::migrate(&pool).await {
        tracing::error!(error = %e, "database migration failed");
        return ExitCode::FAILURE;
    }
    let client = match kev::http_client() {
        Ok(client) => client,
        Err(e) => {
            tracing::error!(error = %e, "HTTP client build failed");
            return ExitCode::FAILURE;
        }
    };

    let listener = match tokio::net::TcpListener::bind(config.bind_addr).await {
        Ok(listener) => listener,
        Err(e) => {
            tracing::error!(bind = %config.bind_addr, error = %e, "bind failed");
            return ExitCode::FAILURE;
        }
    };

    // F-07: the EFFECTIVE bind address (listener.local_addr resolves
    // an ephemeral :0 port to the port actually chosen) feeds both
    // the Host allow-list and the logs — config.bind_addr would
    // allowlist port 0 and reject every real request.
    let bind_addr = listener.local_addr().unwrap_or(config.bind_addr);

    // A non-loopback bind on an unauthenticated API is a loud
    // warning, not an error — someone may know what they're doing —
    // but it must never be silent.
    if !bind_addr.ip().is_loopback() {
        tracing::warn!(
            bind = %bind_addr,
            "WARNING: binding a non-loopback address; this API has NO authentication, and its Host allow-list still accepts only 127.0.0.1/localhost/[::1], so other machines' browsers get 403"
        );
    }
    tracing::info!(
        database = %config.resolved_db_path,
        bind = %bind_addr,
        "starting Security Hub server"
    );

    let app = build_router(
        AppState {
            pool,
            client,
            sync_lock: Arc::new(tokio::sync::Mutex::new(())),
        },
        bind_addr,
    );
    match axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            tracing::error!(error = %e, "server exited with error");
            ExitCode::FAILURE
        }
    }
}

// ---------------------------------------------------------------------
// Tests: in-process, oneshot, in-memory DB, no network
// ---------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routes::build_router_with_timeout;
    use axum::body::Body;
    use axum::extract::Request;
    use axum::http::header::{CONTENT_TYPE, HOST};
    use axum::http::StatusCode;
    use axum::Router;
    use std::time::Duration;
    use tower::ServiceExt;
    use vulnwatch_core::db::MatchStatusFilter;
    use vulnwatch_core::matcher;
    use vulnwatch_core::models::{Asset, Match, MatchStatus, NewAsset, Vulnerability};

    const JSON_CT: Option<&str> = Some("application/json");
    const HOST_OK: &str = "127.0.0.1:3000";

    async fn test_app() -> (Router, AppState) {
        // 1 connection: in-memory DBs live per connection.
        let pool = db::connect("sqlite::memory:", 1)
            .await
            .expect("connect test db");
        db::migrate(&pool).await.expect("run migrations");
        let state = AppState {
            pool,
            client: kev::http_client().expect("http client"),
            sync_lock: Arc::new(tokio::sync::Mutex::new(())),
        };
        let router = build_router(state.clone(), "127.0.0.1:3000".parse().expect("bind addr"));
        (router, state)
    }

    async fn test_app_with_timeout(timeout: Duration) -> (Router, AppState) {
        let pool = db::connect("sqlite::memory:", 1)
            .await
            .expect("connect test db");
        db::migrate(&pool).await.expect("run migrations");
        let state = AppState {
            pool,
            client: kev::http_client().expect("http client"),
            sync_lock: Arc::new(tokio::sync::Mutex::new(())),
        };
        let router = build_router_with_timeout(
            state.clone(),
            "127.0.0.1:3000".parse().expect("bind addr"),
            timeout,
        );
        (router, state)
    }

    fn request(
        method: &str,
        uri: &str,
        body: &str,
        host: Option<&str>,
        content_type: Option<&str>,
    ) -> Request<Body> {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(host) = host {
            builder = builder.header(HOST, host);
        }
        if let Some(ct) = content_type {
            builder = builder.header(CONTENT_TYPE, ct);
        }
        builder
            .body(Body::from(body.to_string()))
            .expect("build request")
    }

    /// A normal browser/curl-shaped request: valid Host, JSON body
    /// content type when a body is present.
    fn json_request(method: &str, uri: &str, body: &str) -> Request<Body> {
        let ct = if body.is_empty() { None } else { JSON_CT };
        request(method, uri, body, Some(HOST_OK), ct)
    }

    async fn send(app: &Router, request: Request<Body>) -> (StatusCode, String) {
        let response = app.clone().oneshot(request).await.expect("oneshot");
        let status = response.status();
        let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read body");
        (
            status,
            String::from_utf8(bytes.to_vec()).expect("utf8 body"),
        )
    }

    /// VW-04: every client-facing error body is JSON `{"error": "..."}`
    /// with a short generic message — never serde/driver internals.
    fn assert_generic_json_error(body: &str, forbidden: &[&str]) {
        let value: serde_json::Value = serde_json::from_str(body)
            .unwrap_or_else(|_| panic!("expected JSON error body, got: {body}"));
        let msg = value["error"]
            .as_str()
            .unwrap_or_else(|| panic!("error key must be a string, got: {body}"));
        assert!(!msg.is_empty(), "error message must not be empty: {body}");
        for f in forbidden {
            assert!(!body.contains(f), "body leaked {f:?}: {body}");
        }
    }

    /// Error bodies must never leak driver details or local paths.
    fn assert_no_leak(body: &str) {
        assert!(!body.contains("sqlx"), "leaked driver detail: {body}");
        assert!(!body.contains("/home/"), "leaked a local path: {body}");
        assert!(!body.contains("sqlite"), "leaked db detail: {body}");
    }

    const ASSET_JSON: &str =
        r#"{"name":"lodash","ecosystem":"npm","version":"4.17.20","notes":""}"#;

    async fn create_asset_via_api(app: &Router) -> serde_json::Value {
        let (status, body) = send(app, json_request("POST", "/api/assets", ASSET_JSON)).await;
        assert_eq!(status, StatusCode::CREATED, "{body}");
        serde_json::from_str(&body).expect("asset json")
    }

    /// Seed one asset + one match through core directly (the API
    /// has no endpoint that creates matches — sync does that).
    async fn seed_match(state: &AppState) -> (Asset, Match) {
        let asset = db::create_asset(
            &state.pool,
            &NewAsset {
                name: "lodash".to_string(),
                ecosystem: vulnwatch_core::models::Ecosystem::Npm,
                version: "4.17.20".to_string(),
                notes: String::new(),
            },
        )
        .await
        .expect("create asset");
        let vuln = Vulnerability {
            id: "GHSA-seed".to_string(),
            summary: "seeded vuln".to_string(),
            published: None,
            modified: None,
            severity: Some("CRITICAL".to_string()),
            cvss_vector: None,
            in_kev: false,
            fixed_versions: vec![],
            source: "osv".to_string(),
            aliases: vec![],
        };
        matcher::apply_scan_results(&state.pool, &asset, &[vuln])
            .await
            .expect("apply seed");
        let detail = db::list_matches(&state.pool, Some(asset.id), MatchStatusFilter::All)
            .await
            .expect("list")
            .into_iter()
            .next()
            .expect("seeded match");
        let m = Match {
            id: detail.id,
            asset_id: detail.asset_id,
            vuln_id: detail.vuln_id,
            status: detail.status,
            priority: detail.priority,
            first_seen: detail.first_seen,
        };
        (asset, m)
    }

    #[tokio::test]
    async fn asset_crud_round_trip() {
        let (app, _state) = test_app().await;

        let created = create_asset_via_api(&app).await;
        assert_eq!(created["name"], "lodash");
        assert_eq!(created["ecosystem"], "npm"); // enum serializes to OSV name
        let id = created["id"].as_i64().expect("id");

        let (status, body) = send(&app, json_request("GET", "/api/assets", "")).await;
        assert_eq!(status, StatusCode::OK);
        let list: serde_json::Value = serde_json::from_str(&body).expect("list json");
        assert_eq!(list.as_array().expect("array").len(), 1);

        let updated_body =
            r#"{"name":"lodash","ecosystem":"npm","version":"4.17.21","notes":"bumped"}"#;
        let (status, body) = send(
            &app,
            json_request("PUT", &format!("/api/assets/{id}"), updated_body),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let updated: serde_json::Value = serde_json::from_str(&body).expect("updated json");
        assert_eq!(updated["version"], "4.17.21");
        assert_eq!(updated["notes"], "bumped");

        let (status, body) = send(
            &app,
            json_request("DELETE", &format!("/api/assets/{id}"), ""),
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT, "{body}");
        assert!(body.is_empty());

        let (status, body) = send(&app, json_request("GET", "/api/assets", "")).await;
        assert_eq!(status, StatusCode::OK);
        let list: serde_json::Value = serde_json::from_str(&body).expect("list json");
        assert!(list.as_array().expect("array").is_empty());
    }

    #[tokio::test]
    async fn validation_error_is_400_with_json_error_body() {
        let (app, _state) = test_app().await;
        let bad = r#"{"name":"","ecosystem":"npm","version":"1.0.0","notes":""}"#;
        let (status, body) = send(&app, json_request("POST", "/api/assets", bad)).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_no_leak(&body);
        let value: serde_json::Value = serde_json::from_str(&body).expect("error json");
        assert!(
            value["error"]
                .as_str()
                .expect("error message")
                .contains("name"),
            "{body}"
        );
    }

    #[tokio::test]
    async fn duplicate_asset_is_409() {
        let (app, _state) = test_app().await;
        create_asset_via_api(&app).await;
        let (status, body) = send(&app, json_request("POST", "/api/assets", ASSET_JSON)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_no_leak(&body);
        let value: serde_json::Value = serde_json::from_str(&body).expect("error json");
        assert!(value["error"]
            .as_str()
            .expect("error message")
            .contains("already exists"));
    }

    #[tokio::test]
    async fn missing_asset_is_404() {
        let (app, _state) = test_app().await;
        let (status, body) = send(&app, json_request("PUT", "/api/assets/9999", ASSET_JSON)).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_no_leak(&body);

        let (status, body) = send(&app, json_request("DELETE", "/api/assets/9999", "")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_no_leak(&body);
    }

    #[tokio::test]
    async fn patch_match_acknowledges_and_rejects_fixed_and_garbage() {
        let (app, state) = test_app().await;
        let (_asset, m) = seed_match(&state).await;

        // acknowledged: fine, and the response is the updated Match.
        let (status, body) = send(
            &app,
            json_request(
                "PATCH",
                &format!("/api/matches/{}", m.id),
                r#"{"status":"acknowledged"}"#,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let patched: serde_json::Value = serde_json::from_str(&body).expect("match json");
        assert_eq!(patched["status"], "acknowledged"); // lowercase wire value
        assert_eq!(patched["priority"], "High"); // CRITICAL label + no fix (Step 8 rule)

        // fixed: sync-owned, the API refuses it.
        let (status, body) = send(
            &app,
            json_request(
                "PATCH",
                &format!("/api/matches/{}", m.id),
                r#"{"status":"fixed"}"#,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_no_leak(&body);

        // garbage status: 400 too.
        let (status, body) = send(
            &app,
            json_request(
                "PATCH",
                &format!("/api/matches/{}", m.id),
                r#"{"status":"whatever"}"#,
            ),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_no_leak(&body);

        // unknown match id: 404.
        let (status, body) = send(
            &app,
            json_request("PATCH", "/api/matches/9999", r#"{"status":"ignored"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_no_leak(&body);
    }

    #[tokio::test]
    async fn ignoring_and_reopening_a_match_preserves_history() {
        let (app, state) = test_app().await;
        let (_, original) = seed_match(&state).await;
        let uri = format!("/api/matches/{}", original.id);

        for target in ["acknowledged", "ignored", "new"] {
            let body = format!(r#"{{"status":"{target}"}}"#);
            let (status, response) = send(&app, json_request("PATCH", &uri, &body)).await;
            assert_eq!(status, StatusCode::OK, "{response}");
            let updated: serde_json::Value = serde_json::from_str(&response).expect("match");
            assert_eq!(updated["status"], target);
            assert_eq!(updated["id"], original.id);
            assert_eq!(
                updated["first_seen"],
                serde_json::json!(original.first_seen)
            );
            let (status, active) = send(&app, json_request("GET", "/api/matches", "")).await;
            assert_eq!(status, StatusCode::OK);
            let matches: Vec<serde_json::Value> = serde_json::from_str(&active).expect("matches");
            assert_eq!(matches.len(), usize::from(target != "ignored"));
        }
    }

    #[tokio::test]
    async fn patch_match_rejects_transitions_from_fixed() {
        // VW-05: `fixed` is sync-owned in both directions — the API rejects
        // setting it (covered above) and must also refuse to move a match
        // *out* of fixed (the frontend hides actions on fixed rows, but the
        // API is the enforcement point).
        let (app, state) = test_app().await;
        let (asset, m) = seed_match(&state).await;

        // Sync fixes it: an empty successful scan marks New -> Fixed.
        matcher::apply_scan_results(&state.pool, &asset, &[])
            .await
            .expect("apply empty");

        for target in ["new", "acknowledged", "ignored"] {
            let body = format!(r#"{{"status":"{target}"}}"#);
            let (status, resp) = send(
                &app,
                json_request("PATCH", &format!("/api/matches/{}", m.id), &body),
            )
            .await;
            assert_eq!(
                status,
                StatusCode::BAD_REQUEST,
                "PATCH fixed->{target} must be 400, got {resp}"
            );
            assert_no_leak(&resp);
        }

        // Still Fixed afterwards (nothing was resurrected).
        let fixed = db::list_matches(
            &state.pool,
            Some(asset.id),
            MatchStatusFilter::Only(MatchStatus::Fixed),
        )
        .await
        .expect("list fixed");
        assert_eq!(fixed.len(), 1);
        assert_eq!(fixed[0].id, m.id);

        // Unknown id is still 404 (not masked by the fixed check).
        let (status, body) = send(
            &app,
            json_request("PATCH", "/api/matches/9999", r#"{"status":"new"}"#),
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    }

    #[tokio::test]
    async fn matches_endpoints_filtering_and_shape() {
        let (app, state) = test_app().await;
        let (asset, m) = seed_match(&state).await;

        // Default view: the new match shows, joined with asset+vuln.
        let (status, body) = send(&app, json_request("GET", "/api/matches", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let list: serde_json::Value = serde_json::from_str(&body).expect("matches json");
        let arr = list.as_array().expect("array");
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0]["status"], "new");
        assert_eq!(arr[0]["asset"]["name"], "lodash");
        assert_eq!(arr[0]["vulnerability"]["id"], "GHSA-seed");

        // Per-asset route works; unknown asset 404s.
        let (status, _) = send(
            &app,
            json_request("GET", &format!("/api/assets/{}/matches", asset.id), ""),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, body) = send(&app, json_request("GET", "/api/assets/9999/matches", "")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_no_leak(&body);

        // ?status= picks exactly one status; bogus value is a 400.
        let (status, body) = send(&app, json_request("GET", "/api/matches?status=new", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body)
                .expect("json")
                .as_array()
                .expect("array")
                .len(),
            1
        );
        let (status, body) = send(&app, json_request("GET", "/api/matches?status=bogus", "")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        // F-10: the message must mention every accepted value, incl. `all`.
        assert!(
            body.contains("all, new, acknowledged, ignored, fixed"),
            "status error should list `all`: {body}"
        );
        assert_no_leak(&body);

        // Simulate sync fixing it (empty successful scan), then the
        // default view hides it but ?status=fixed finds it.
        matcher::apply_scan_results(&state.pool, &asset, &[])
            .await
            .expect("apply empty");
        let _ = m;
        let (status, body) = send(&app, json_request("GET", "/api/matches", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(serde_json::from_str::<serde_json::Value>(&body)
            .expect("json")
            .as_array()
            .expect("array")
            .is_empty());
        let (status, body) = send(&app, json_request("GET", "/api/matches?status=fixed", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body)
                .expect("json")
                .as_array()
                .expect("array")
                .len(),
            1
        );
        // asset_id filter composes with status.
        let uri = format!("/api/matches?asset_id={}&status=fixed", asset.id);
        let (status, body) = send(&app, json_request("GET", &uri, "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&body)
                .expect("json")
                .as_array()
                .expect("array")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn wrong_content_type_is_415() {
        let (app, _state) = test_app().await;
        let req = request(
            "POST",
            "/api/assets",
            ASSET_JSON,
            Some(HOST_OK),
            Some("text/plain"),
        );
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE, "{body}");
        assert_no_leak(&body);
    }

    #[tokio::test]
    async fn bad_or_missing_host_is_rejected() {
        let (app, _state) = test_app().await;

        // DNS-rebinding shape: a foreign domain (even at our port).
        let req = request("GET", "/api/assets", "", Some("evil.example:3000"), None);
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_no_leak(&body);

        // Right hostname, wrong port.
        let req = request("GET", "/api/assets", "", Some("localhost:9999"), None);
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::FORBIDDEN, "{body}");
        assert_no_leak(&body);

        // No Host header at all.
        let req = request("GET", "/api/assets", "", None, None);
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
        assert_no_leak(&body);

        // F-07: IPv6 loopback Host is allowed at the right port.
        let req = request("GET", "/api/assets", "", Some("[::1]:3000"), None);
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }

    #[tokio::test]
    async fn module_routes_share_host_and_cross_origin_protections() {
        let (app, _) = test_app().await;
        for (method, uri) in [
            ("POST", "/api/assets"),
            ("PUT", "/api/assets/1"),
            ("DELETE", "/api/assets/1"),
            ("GET", "/api/assets/1/matches"),
            ("GET", "/api/matches"),
            ("PATCH", "/api/matches/1"),
            ("POST", "/api/sync"),
        ] {
            // A foreign Host must fail before extractors or Content-Type checks.
            let foreign = request(method, uri, "", Some("other.invalid:3000"), None);
            let (status, _) = send(&app, foreign).await;
            assert_eq!(status, StatusCode::FORBIDDEN, "{method} {uri}");

            let preflight = Request::builder()
                .method("OPTIONS")
                .uri(uri)
                .header(HOST, HOST_OK)
                .header("Origin", "https://other.invalid")
                .header("Access-Control-Request-Method", method)
                .header("Access-Control-Request-Headers", "content-type")
                .body(Body::empty())
                .expect("preflight");
            let response = app.clone().oneshot(preflight).await.expect("oneshot");
            assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
            assert!(!response
                .headers()
                .contains_key("access-control-allow-origin"));
        }
    }

    #[tokio::test]
    async fn request_timeout_is_408_json() {
        // R-06d: hold the pool's only connection so the handler stalls
        // past the (test-shrunk) timeout; the TimeoutLayer's empty 408
        // must come back JSON-wrapped by jsonify_error_responses.
        let (app, state) = test_app_with_timeout(Duration::from_millis(50)).await;
        let _held_conn = state.pool.acquire().await.expect("hold only connection");

        let (status, body) = send(&app, json_request("GET", "/api/assets", "")).await;
        assert_eq!(status, StatusCode::REQUEST_TIMEOUT, "{body}");
        let value: serde_json::Value = serde_json::from_str(&body).expect("error json");
        assert_eq!(value["error"], "request timeout", "{body}");
        assert_no_leak(&body);
    }

    #[tokio::test]
    async fn concurrent_sync_is_409() {
        let (app, state) = test_app().await;
        // Hold the sync lock the way a running sync would.
        let _guard = state.sync_lock.lock().await;
        // `{}` body = JSON Content-Type per the VW-01 sync contract.
        let (status, body) = send(&app, json_request("POST", "/api/sync", "{}")).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_no_leak(&body);
        let value: serde_json::Value = serde_json::from_str(&body).expect("error json");
        assert!(value["error"]
            .as_str()
            .expect("error message")
            .contains("already running"));
    }

    #[tokio::test]
    async fn status_all_returns_matches_of_every_status() {
        // VW-10: ?status=all is a first-class filter (core
        // MatchStatusFilter::All), not a 400 — the frontend's "All" view
        // is a single request instead of four merged ones.
        let (app, state) = test_app().await;
        let (asset, _m) = seed_match(&state).await;

        let (status, body) = send(&app, json_request("GET", "/api/matches?status=all", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let all: serde_json::Value = serde_json::from_str(&body).expect("json");
        assert_eq!(all.as_array().expect("array").len(), 1, "{body}");
        assert_eq!(all[0]["status"], "new");

        // After sync fixes it, All still returns it (Active would not).
        matcher::apply_scan_results(&state.pool, &asset, &[])
            .await
            .expect("apply empty");
        let (status, body) = send(&app, json_request("GET", "/api/matches?status=all", "")).await;
        assert_eq!(status, StatusCode::OK, "{body}");
        let all: serde_json::Value = serde_json::from_str(&body).expect("json");
        assert_eq!(all.as_array().expect("array").len(), 1, "{body}");
        assert_eq!(all[0]["status"], "fixed");
    }

    #[tokio::test]
    async fn sync_requires_json_content_type() {
        // VW-01: sync is a mutating endpoint like the others, so a
        // cross-site "simple request" (text/plain or no Content-Type, no
        // preflight) must be rejected 415 before the handler runs. The
        // lock is held so the JSON case reaches the handler (409 already
        // running) without touching the network.
        let (app, state) = test_app().await;
        let _guard = state.sync_lock.lock().await;

        for (label, ct) in [
            ("text/plain", Some("text/plain")),
            ("missing", None),
            ("form-encoded", Some("application/x-www-form-urlencoded")),
        ] {
            let req = request("POST", "/api/sync", "{}", Some(HOST_OK), ct);
            let (status, body) = send(&app, req).await;
            assert_eq!(
                status,
                StatusCode::UNSUPPORTED_MEDIA_TYPE,
                "{label} sync must be 415, got {body}"
            );
            assert_no_leak(&body);
        }

        // JSON Content-Type with the frontend's `{}` body gets through the
        // guard to the handler (409 here only because the lock is held).
        let req = request(
            "POST",
            "/api/sync",
            "{}",
            Some(HOST_OK),
            Some("application/json"),
        );
        let (status, body) = send(&app, req).await;
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert!(body.contains("already running"), "{body}");
    }

    #[tokio::test]
    async fn extractor_rejections_are_generic_json_errors() {
        // VW-04: malformed JSON / missing fields / bad enums / bad query
        // params / malformed sync body all return {"error": "..."} with
        // the status Axum would have used, and no serde internals.
        let (app, state) = test_app().await;
        // Held so a malformed sync body is rejected by its extractor
        // before the handler (and never reaches the network).
        let _lock = state.sync_lock.lock().await;

        let cases: Vec<(&str, Request<Body>, StatusCode, Vec<&str>)> = vec![
            (
                "malformed JSON (POST assets)",
                json_request("POST", "/api/assets", "{bad json"),
                StatusCode::BAD_REQUEST,
                vec!["Failed to parse", "key must be a string", "at line"],
            ),
            (
                "malformed JSON (PUT asset)",
                json_request("PUT", "/api/assets/1", "{bad json"),
                StatusCode::BAD_REQUEST,
                vec!["Failed to parse", "at line"],
            ),
            (
                "malformed JSON (PATCH match)",
                json_request("PATCH", "/api/matches/1", "{bad json"),
                StatusCode::BAD_REQUEST,
                vec!["Failed to parse", "at line"],
            ),
            (
                "missing field (POST assets)",
                json_request("POST", "/api/assets", r#"{"name":"x"}"#),
                StatusCode::UNPROCESSABLE_ENTITY,
                vec!["missing field", "Failed to deserialize"],
            ),
            (
                "invalid ecosystem (POST assets)",
                json_request(
                    "POST",
                    "/api/assets",
                    r#"{"name":"x","ecosystem":"maven","version":"1","notes":""}"#,
                ),
                StatusCode::UNPROCESSABLE_ENTITY,
                vec!["unknown variant", "Failed to deserialize"],
            ),
            (
                "bad query param (GET matches)",
                json_request("GET", "/api/matches?asset_id=abc", ""),
                StatusCode::BAD_REQUEST,
                vec!["invalid digit", "Failed to deserialize"],
            ),
            (
                "malformed JSON (POST sync)",
                json_request("POST", "/api/sync", "{bad json"),
                StatusCode::BAD_REQUEST,
                vec!["Failed to parse", "at line"],
            ),
        ];
        for (label, req, expected, forbidden) in cases {
            let (status, body) = send(&app, req).await;
            assert_eq!(status, expected, "{label}: {body}");
            assert_generic_json_error(&body, &forbidden);
            assert_no_leak(&body);
        }
    }

    #[tokio::test]
    async fn unmatched_route_and_wrong_method_are_json_errors() {
        // VW-04: unmatched routes get a JSON 404 body (not empty), and
        // wrong-method on a known path gets a JSON error too.
        let (app, _state) = test_app().await;

        let (status, body) = send(&app, json_request("GET", "/api/nope", "")).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
        assert_generic_json_error(&body, &[]);

        let (status, body) = send(&app, json_request("GET", "/api/assets/9999", "")).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{body}");
        assert_generic_json_error(&body, &[]);
    }

    #[tokio::test]
    async fn oversized_body_is_413() {
        let (app, _state) = test_app().await;
        let big_notes = "x".repeat(20 * 1024);
        let body = format!(
            r#"{{"name":"lodash","ecosystem":"npm","version":"4.17.20","notes":"{big_notes}"}}"#
        );
        let (status, resp_body) = send(&app, json_request("POST", "/api/assets", &body)).await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE, "{resp_body}");
        assert_no_leak(&resp_body);
        // VW-04: 413 is JSON too, with no extractor internals.
        assert_generic_json_error(&resp_body, &["Failed to buffer"]);
    }

    #[test]
    fn resolved_db_path_is_absolute_for_relative_urls() {
        assert!(resolved_db_path("sqlite://vulnwatch.db").starts_with('/'));
        assert_eq!(resolved_db_path("sqlite:///tmp/x.db"), "/tmp/x.db");
        assert!(resolved_db_path("sqlite:relative.db").starts_with('/'));
        assert_eq!(resolved_db_path("sqlite::memory:"), "in-memory database");
        assert_eq!(resolved_db_path("sqlite:///tmp/y.db?mode=rwc"), "/tmp/y.db");
    }
}
