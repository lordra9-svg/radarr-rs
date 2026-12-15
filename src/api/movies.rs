use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::AppState;
use crate::api::dto::{CreateMovie, UpdateMovie};
use crate::error::ApiError;
use crate::models::Movie;

pub async fn list(State(state): State<AppState>) -> Result<Json<Vec<Movie>>, ApiError> {
    Ok(Json(state.movies.list().await?))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<Movie>, ApiError> {
    Ok(Json(state.movies.get(id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<CreateMovie>,
) -> Result<(StatusCode, Json<Movie>), ApiError> {
    let movie = state.movies.create(input.into()).await?;

    Ok((StatusCode::CREATED, Json(movie)))
}

pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<UpdateMovie>,
) -> Result<Json<Movie>, ApiError> {
    Ok(Json(state.movies.update(id, input.into()).await?))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    state.movies.delete(id).await?;

    Ok(StatusCode::NO_CONTENT)
}
