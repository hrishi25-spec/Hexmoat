//! Vuln Watch routes keep their original /api paths and JSON contracts.

use std::str::FromStr;
use std::time::Duration;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path as PathParam, Query, State};
use axum::http::StatusCode;
use axum::middleware;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post, put};
use axum::{Json, Router};
use serde::Deserialize;
use tower_http::timeout::TimeoutLayer;
use vulnwatch_core::db::{self, MatchStatusFilter};
use vulnwatch_core::error::AppError;
use vulnwatch_core::matcher;
use vulnwatch_core::models::{Asset, Match, MatchDetail, MatchStatus, NewAsset};

use super::{error_response, generic_error_message, require_json_content_type};
use crate::AppState;

pub(super) fn router(timeout: Duration) -> Router<AppState> {
    // Every route EXCEPT sync: 30 s timeout via a tower-http layer
    // (it answers 408 itself, so no error-handling layer is needed).
    // Body-carrying routes additionally get the Content-Type guard
    // as a method-router layer inside the route.
    let guarded = Router::new()
        .route(
            "/api/assets",
            get(list_assets)
                .post(create_asset)
                .layer(middleware::from_fn(require_json_content_type)),
        )
        .route(
            "/api/assets/{id}",
            put(update_asset)
                .delete(delete_asset)
                .layer(middleware::from_fn(require_json_content_type)),
        )
        .route("/api/assets/{id}/matches", get(list_asset_matches))
        .route("/api/matches", get(list_matches_handler))
        .route(
            "/api/matches/{id}",
            patch(patch_match).layer(middleware::from_fn(require_json_content_type)),
        )
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            timeout,
        ));

    // Sync sits OUTSIDE the guarded router only so the 30 s timeout layer
    // does not apply to it — it DOES get the JSON Content-Type guard
    // (VW-01): the frontend sends a `{}` body, and a cross-origin simple
    // request cannot set `application/json` without a preflight that
    // this server (no CORS layer) will never approve.
    Router::new().merge(guarded).route(
        "/api/sync",
        post(sync).layer(middleware::from_fn(require_json_content_type)),
    )
}

// ---------------------------------------------------------------------
// Error translation (core AppError -> HTTP)
// ---------------------------------------------------------------------

/// Newtype wrapper around core's `AppError`.
///
/// Why the wrapper exists — Rust's **orphan rule**: you may only
/// implement a trait for a type when the trait OR the type is local
/// to your crate. `IntoResponse` (axum) and `AppError`
/// (vulnwatch-core) are both foreign to this server crate, so
/// `impl IntoResponse for AppError` here would be illegal (and
/// putting the impl in core would drag axum into the HTTP-agnostic
/// library). Wrapping `AppError` in a server-local newtype makes
/// the impl legal — the wrapper's whole job is this translation.
struct ApiError(AppError);

impl From<AppError> for ApiError {
    /// This one-liner is what lets handlers use `?` on core calls
    /// (`db::create_asset(...).await?`) and return
    /// `Result<_, ApiError>` without manual mapping at every site.
    fn from(err: AppError) -> Self {
        ApiError(err)
    }
}

impl IntoResponse for ApiError {
    /// Mapping: Validation -> 400 (the duplicate-asset Validation,
    /// distinguished via core's named constant -> 409), NotFound ->
    /// 404, everything else -> 500 with a GENERIC message. The real
    /// cause of a 500 is logged with tracing for the operator and
    /// NEVER sent to the client — database/SQL/network details
    /// (driver messages, paths) stay on the server side.
    fn into_response(self) -> Response {
        match &self.0 {
            AppError::Validation(msg) if msg == db::DUPLICATE_ASSET_MESSAGE => {
                error_response(StatusCode::CONFLICT, msg)
            }
            AppError::Validation(msg) => error_response(StatusCode::BAD_REQUEST, msg),
            AppError::NotFound(msg) => error_response(StatusCode::NOT_FOUND, msg),
            other => {
                tracing::error!(error = %other, "request failed with internal error");
                error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
            }
        }
    }
}

// ---------------------------------------------------------------------
// Handlers
// ---------------------------------------------------------------------

async fn list_assets(State(state): State<AppState>) -> Result<Json<Vec<Asset>>, ApiError> {
    Ok(Json(db::list_assets(&state.pool).await?))
}

async fn create_asset(
    State(state): State<AppState>,
    Json(payload): Json<NewAsset>,
) -> Result<(StatusCode, Json<Asset>), ApiError> {
    let created = db::create_asset(&state.pool, &payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn update_asset(
    State(state): State<AppState>,
    PathParam(id): PathParam<i64>,
    Json(payload): Json<NewAsset>,
) -> Result<Json<Asset>, ApiError> {
    Ok(Json(db::update_asset(&state.pool, id, &payload).await?))
}

async fn delete_asset(
    State(state): State<AppState>,
    PathParam(id): PathParam<i64>,
) -> Result<StatusCode, ApiError> {
    db::delete_asset(&state.pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Query parameters for `GET /api/matches`. Both optional:
/// no `status` -> Active only (hides fixed/ignored), no `asset_id`
/// -> all assets.
#[derive(Debug, Deserialize)]
struct MatchListQuery {
    status: Option<String>,
    asset_id: Option<i64>,
}

/// Parse the optional `?status=` value into a core filter. An
/// unrecognized value is a 400 with a generic message (the supplied
/// value is deliberately not echoed back).
fn status_filter(raw: Option<&str>) -> Result<MatchStatusFilter, ApiError> {
    match raw {
        None => Ok(MatchStatusFilter::Active),
        // VW-10: `all` is every status (core's MatchStatusFilter::All),
        // so the frontend's All view is one request, not four merged.
        Some(s) if s.trim() == "all" => Ok(MatchStatusFilter::All),
        Some(s) => MatchStatus::from_str(s.trim())
            .map(MatchStatusFilter::Only)
            .map_err(|_| {
                ApiError(AppError::Validation(
                    "unknown status (expected one of: all, new, acknowledged, ignored, fixed)"
                        .to_string(),
                ))
            }),
    }
}

async fn list_matches_handler(
    State(state): State<AppState>,
    Query(query): Query<MatchListQuery>,
) -> Result<Json<Vec<MatchDetail>>, ApiError> {
    let filter = status_filter(query.status.as_deref())?;
    let matches = db::list_matches(&state.pool, query.asset_id, filter).await?;
    Ok(Json(matches))
}

async fn list_asset_matches(
    State(state): State<AppState>,
    PathParam(id): PathParam<i64>,
) -> Result<Json<Vec<MatchDetail>>, ApiError> {
    // 404 for a nonexistent asset (rather than a misleading empty
    // list), then the same Active-only view as /api/matches.
    db::get_asset(&state.pool, id).await?;
    let matches = db::list_matches(&state.pool, Some(id), MatchStatusFilter::Active).await?;
    Ok(Json(matches))
}

/// PATCH body: `{"status": "acknowledged"}`.
#[derive(Debug, Deserialize)]
struct PatchMatchStatus {
    status: String,
}

async fn patch_match(
    State(state): State<AppState>,
    PathParam(id): PathParam<i64>,
    Json(payload): Json<PatchMatchStatus>,
) -> Result<Json<Match>, ApiError> {
    let status = MatchStatus::from_str(payload.status.trim()).map_err(|_| {
        ApiError(AppError::Validation(
            "unknown status (expected one of: new, acknowledged, ignored)".to_string(),
        ))
    })?;
    // `fixed` is sync-owned state (set when a vuln vanishes from
    // OSV), never a client choice — reject it here even though it
    // parses fine as a MatchStatus.
    if status == MatchStatus::Fixed {
        return Err(ApiError(AppError::Validation(
            "status 'fixed' cannot be set via the API; it is set by sync".to_string(),
        )));
    }
    // VW-05: `fixed` is sync-owned in the other direction too. The refusal
    // lives in the UPDATE itself (db::update_match_status guards on status),
    // so a sync fixing the match between any earlier read and this write
    // cannot be raced. Unknown id -> 404; fixed -> 400, both from db.
    let updated = db::update_match_status(&state.pool, id, status).await?;
    Ok(Json(updated))
}

/// POST /api/sync — run a full sync and return its report.
///
/// `try_lock` (not `lock`) so a second call while one is running
/// gets an immediate 409 instead of queueing. The sync itself runs
/// in a spawned task and we await its JoinHandle: if the client
/// disconnects, the handler future is dropped but the spawned task
/// is owned by the runtime and runs to completion — a half-applied
/// sync is impossible (apply is transactional per asset anyway).
/// The lock guard is MOVED into the task so the lock stays held
/// until the sync finishes, even if this handler goes away. No
/// timeout layer wraps this route (see router).
///
/// The `{}` JSON body the frontend sends is extracted as a `Value`
/// (contents ignored) purely so malformed/oversized bodies are
/// rejected here with a generic JSON error (VW-04) instead of being
/// silently ignored — extraction runs before the handler body, so a
/// malformed body is 400 even while another sync holds the lock.
async fn sync(
    State(state): State<AppState>,
    payload: Result<Json<serde_json::Value>, JsonRejection>,
) -> Response {
    if let Err(rej) = payload {
        let status = rej.status();
        return error_response(status, generic_error_message(status));
    }
    let guard = match state.sync_lock.clone().try_lock_owned() {
        Ok(guard) => guard,
        Err(_) => return error_response(StatusCode::CONFLICT, "a sync is already running"),
    };
    let pool = state.pool.clone();
    let client = state.client.clone();
    let join = tokio::spawn(async move {
        let _guard = guard; // held for the whole sync, inside the task
        matcher::sync_all(&pool, &client).await
    });
    match join.await {
        Ok(report) => Json(report).into_response(),
        Err(e) => {
            // A panicked sync task: log the real cause, generic 500.
            tracing::error!(error = %e, "sync task failed");
            error_response(StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
        }
    }
}
