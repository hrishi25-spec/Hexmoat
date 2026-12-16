//! HTTP policy shared by every Security Hub route.
//!
//! The unauthenticated API accepts only loopback Host values at the
//! listening port. This rejects DNS rebinding before request processing.
//! JSON writes require a non-simple content type. There is no CORS layer
//! to approve cross-origin preflights or expose responses to other sites.

mod vuln_watch;

use std::net::SocketAddr;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Extension, Request};
use axum::http::header::{CONTENT_LENGTH, CONTENT_TYPE, HOST};
use axum::http::{HeaderValue, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use serde::Serialize;

use crate::AppState;

/// Request body cap for every route (assets/patches are tiny JSON).
const MAX_BODY_BYTES: usize = 16 * 1024;

/// Timeout for every route except sync (a sync legitimately takes
/// minutes; everything else should answer in well under 30 s).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// JSON error body used for every error this server originates:
/// `{"error": "..."}`. Nothing else is ever added to it.
#[derive(Debug, Serialize)]
struct ErrorBody {
    error: String,
}

/// Short generic client-facing message per status (VW-04): used for
/// extractor rejections and other non-JSON error responses so clients
/// see `{"error": "..."}` with no serde/driver internals, at the same
/// status code Axum would have produced.
fn generic_error_message(status: StatusCode) -> &'static str {
    match status {
        StatusCode::BAD_REQUEST => "invalid request",
        StatusCode::NOT_FOUND => "not found",
        StatusCode::METHOD_NOT_ALLOWED => "method not allowed",
        StatusCode::REQUEST_TIMEOUT => "request timeout",
        StatusCode::PAYLOAD_TOO_LARGE => "request body too large",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "Content-Type must be application/json",
        StatusCode::UNPROCESSABLE_ENTITY => "invalid request body",
        _ => "request failed",
    }
}

fn error_response(status: StatusCode, message: &str) -> Response {
    (
        status,
        Json(ErrorBody {
            error: message.to_string(),
        }),
    )
        .into_response()
}

// ---------------------------------------------------------------------
// Middleware: Host allow-list + JSON Content-Type
// ---------------------------------------------------------------------

/// Host values we accept, carried through the app as an `Extension`.
/// Built from the configured bind port at startup.
#[derive(Debug, Clone)]
struct AllowedHosts(Vec<String>);

/// Reject any request whose Host header is not loopback-with-our-port
/// (see the module docs on DNS rebinding). Missing/garbled Host ->
/// 400; present-but-wrong Host -> 403.
async fn require_local_host(
    Extension(allowed): Extension<AllowedHosts>,
    request: Request,
    next: Next,
) -> Response {
    let host = request
        .headers()
        .get(HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::trim);
    match host {
        None => error_response(StatusCode::BAD_REQUEST, "missing Host header"),
        Some(host) if allowed.0.iter().any(|a| a.eq_ignore_ascii_case(host)) => {
            next.run(request).await
        }
        Some(_) => error_response(StatusCode::FORBIDDEN, "Host header not allowed"),
    }
}

/// Require `Content-Type: application/json` on body-carrying methods
/// (POST/PUT/PATCH). Parameters like `; charset=utf-8` are fine.
/// Applied to every route that takes a body — including sync, whose
/// frontend sends a `{}` body solely to carry this header (VW-01:
/// a cross-site simple request cannot send `application/json`
/// without a CORS preflight, and there is no CORS layer).
/// GET/DELETE pass through untouched.
/// True when Content-Type is application/json (parameters allowed).
/// Shared by the request guard and the error normalizer (F-12).
fn is_json_content_type(headers: &axum::http::HeaderMap) -> bool {
    headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .eq_ignore_ascii_case("application/json")
        })
}

async fn require_json_content_type(request: Request, next: Next) -> Response {
    if matches!(
        *request.method(),
        Method::POST | Method::PUT | Method::PATCH
    ) && !is_json_content_type(request.headers())
    {
        return error_response(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Content-Type must be application/json",
        );
    }
    next.run(request).await
}

/// VW-04 error-contract normalization: Axum's own extractor rejections
/// (malformed JSON 400, missing/invalid fields 422, bad query/path params
/// 400, oversized body 413), the timeout layer's empty 408, and the
/// router's empty 404/405 are plain-text or empty responses whose bodies
/// can embed serde internals ("missing field `ecosystem` at line 1…").
/// Replace any non-JSON error response's body with a generic
/// `{"error": "..."}` at the SAME status, preserving headers such as
/// `Allow` (405). Successful and already-JSON responses pass through
/// untouched (body never consumed). Sits inside the Host middleware and
/// outside the body-limit/router layers, so nothing client-reachable
/// produces a non-JSON error.
async fn jsonify_error_responses(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    let status = response.status();
    if status.is_success() || status.is_redirection() {
        return response;
    }
    if is_json_content_type(response.headers()) {
        return response;
    }

    let (mut parts, _body) = response.into_parts();
    // The original body is dropped unread with `_body` at scope end —
    // that is the point: no serde text, field names, or line/column
    // internals reach the client (F-12: no need to buffer-discard it).
    parts
        .headers
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    parts.headers.remove(CONTENT_LENGTH);
    let bytes = serde_json::to_vec(&ErrorBody {
        error: generic_error_message(status).to_string(),
    })
    .unwrap_or_default();
    Response::from_parts(parts, axum::body::Body::from(bytes))
}

// ---------------------------------------------------------------------
// Router
// ---------------------------------------------------------------------

/// Build the full application router for a state + bind address
/// (the port feeds the Host allow-list). `main` and the tests both
/// use this, so tests exercise the exact production stack.
pub(super) fn build_router(state: AppState, bind_addr: SocketAddr) -> Router {
    build_router_with_timeout(state, bind_addr, REQUEST_TIMEOUT)
}

/// R-06d: `build_router` with an injectable per-route timeout, so the
/// 408 integration test can use milliseconds instead of waiting 30 s.
pub(super) fn build_router_with_timeout(
    state: AppState,
    bind_addr: SocketAddr,
    timeout: Duration,
) -> Router {
    let allowed_hosts = AllowedHosts(vec![
        format!("127.0.0.1:{}", bind_addr.port()),
        format!("localhost:{}", bind_addr.port()),
        // F-07: IPv6 loopback browsers send Host: [::1]:<port>.
        format!("[::1]:{}", bind_addr.port()),
    ]);

    vuln_watch::router(timeout)
        // Extractor-level body cap (Json payloads larger than this
        // are rejected with 413 before a handler runs).
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        // VW-04: normalize any non-JSON error response from inside
        // (extractor rejections, timeout 408, router 404/405) into a
        // generic {"error": ...} body at the same status.
        .layer(middleware::from_fn(jsonify_error_responses))
        // Host check is the outermost middleware: a rebound/foreign
        // Host is rejected before anything else looks at the request.
        // The Extension layer is applied after it so it wraps it —
        // requests pass Extension first (which stamps the allow-list
        // onto the request), then the Host middleware reads it.
        .layer(middleware::from_fn(require_local_host))
        .layer(Extension(allowed_hosts))
        .with_state(state)
}
