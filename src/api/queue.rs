use axum::Json;
use axum::extract::Path;
use axum::http::StatusCode;
use serde_json::Value;

use crate::error::ApiError;

pub async fn list() -> Json<Vec<Value>> {
    Json(Vec::new())
}

pub async fn get(Path(id): Path<i64>) -> Result<Json<Value>, ApiError> {
    Err(ApiError::NotFound(format!("queue item {id}")))
}

pub async fn reject(Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    Err(ApiError::NotFound(format!("queue item {id}")))
}
