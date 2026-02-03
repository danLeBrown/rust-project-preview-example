use axum::{
    extract::State,
    routing::get,
    Json, Router,
};
use serde::Serialize;
use crate::state::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(ready))
        .route("/ping", get(ping))
        .route("/stats", get(stats))
        .route("/version", get(version))
}

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    service: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "rust-project-preview-example",
    })
}

#[derive(Serialize)]
struct ReadyResponse {
    ready: bool,
    database: bool,
    redis: bool,
}

async fn ready(State(state): State<AppState>) -> Json<ReadyResponse> {
    let database = state.db.acquire().await.is_ok();
    let redis = async {
        let mut conn = state.redis.get_multiplexed_async_connection().await.ok()?;
        redis::cmd("PING").query_async::<_, String>(&mut conn).await.ok()?;
        Some(())
    }
    .await
    .is_some();
    Json(ReadyResponse {
        ready: database && redis,
        database,
        redis,
    })
}

#[derive(Serialize)]
struct PingResponse {
    pong: bool,
}

async fn ping() -> Json<PingResponse> {
    Json(PingResponse { pong: true })
}

#[derive(Serialize)]
struct StatsResponse {
    message: String,
    request_demo: bool,
}

async fn stats(State(state): State<AppState>) -> Json<StatsResponse> {
    let _ = state.db.acquire().await;
    Json(StatsResponse {
        message: "API is capable of accepting requests".to_string(),
        request_demo: true,
    })
}

#[derive(Serialize)]
struct VersionResponse {
    name: &'static str,
    version: &'static str,
}

async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        name: env!("CARGO_PKG_NAME"),
        version: env!("CARGO_PKG_VERSION"),
    })
}
