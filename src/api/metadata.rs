use axum::Json;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::AppState;
use crate::error::ApiError;
use crate::services::metadata::MetadataStatus;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
}

pub async fn search(
    State(state): State<AppState>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<Value>, ApiError> {
    let results = state.metadata.search(&query.q).await?;

    Ok(Json(json!({ "results": results })))
}

pub async fn movie(
    Path(tmdb_id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Value>, ApiError> {
    let movie = state.metadata.get_movie(tmdb_id).await?;

    Ok(Json(json!({ "movie": movie })))
}

pub async fn status(State(state): State<AppState>) -> Json<MetadataStatus> {
    Json(state.metadata.status())
}
