use axum::Json;
use axum::extract::State;

use crate::AppState;
use crate::models::SystemStatus;

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

pub async fn status(State(state): State<AppState>) -> Json<SystemStatus> {
    Json(SystemStatus {
        app_name: "radarr-rs",
        version: env!("CARGO_PKG_VERSION"),
        started_at: state
            .started_at
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap_or_default(),
        database: "sqlite",
    })
}
