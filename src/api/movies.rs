use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use serde::Deserialize;

use crate::AppState;
use crate::api::dto::{ListMoviesQuery, MovieInput};
use crate::api::movie_resource::MovieResource;
use crate::error::ApiError;
use crate::services::ValidationError;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LookupQuery {
    pub term: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TmdbLookupQuery {
    pub tmdb_id: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteMovieQuery {
    pub delete_files: Option<bool>,
    pub add_import_exclusion: Option<bool>,
}

pub async fn list(
    State(state): State<AppState>,
    Query(query): Query<ListMoviesQuery>,
) -> Result<Json<Vec<MovieResource>>, ApiError> {
    let movies = state.movies.list(query.tmdb_id).await?;
    let resources = movies.iter().map(MovieResource::from_movie).collect();

    Ok(Json(resources))
}

pub async fn get(
    Path(id): Path<i64>,
    State(state): State<AppState>,
) -> Result<Json<MovieResource>, ApiError> {
    let movie = state.movies.get(id).await?;

    Ok(Json(MovieResource::from_movie(&movie)))
}

#[allow(clippy::type_complexity)]
pub async fn create(
    State(state): State<AppState>,
    Json(input): Json<MovieInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<MovieResource>,
    ),
    ApiError,
> {
    let movie = state.movies.create(input.into_create()).await?;
    let location = format!("/api/v3/movie/{}", movie.id);

    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, location)],
        Json(MovieResource::from_movie(&movie)),
    ))
}

#[allow(clippy::type_complexity)]
pub async fn update(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Json(input): Json<MovieInput>,
) -> Result<
    (
        StatusCode,
        [(header::HeaderName, String); 1],
        Json<MovieResource>,
    ),
    ApiError,
> {
    let movie = state.movies.update(id, input.into_update()).await?;
    let location = format!("/api/v3/movie/{}", movie.id);

    Ok((
        StatusCode::ACCEPTED,
        [(header::LOCATION, location)],
        Json(MovieResource::from_movie(&movie)),
    ))
}

pub async fn delete(
    Path(id): Path<i64>,
    State(state): State<AppState>,
    Query(query): Query<DeleteMovieQuery>,
) -> Result<StatusCode, ApiError> {
    if query.delete_files.unwrap_or(false) || query.add_import_exclusion.unwrap_or(false) {
        return Err(ApiError::NotImplemented(
            "deleteFiles and addImportExclusion are not supported".to_string(),
        ));
    }

    state.movies.delete(id).await?;

    Ok(StatusCode::OK)
}

pub async fn lookup(
    State(state): State<AppState>,
    Query(query): Query<LookupQuery>,
) -> Result<Json<Vec<MovieResource>>, ApiError> {
    let term = query.term.unwrap_or_default();

    if term.trim().is_empty() {
        return Err(ApiError::Validation(vec![ValidationError::new(
            "term",
            "Term is required",
        )]));
    }

    let results = state.metadata.search(&term).await?;
    let resources = results.iter().map(MovieResource::from_search).collect();

    Ok(Json(resources))
}

pub async fn lookup_tmdb(
    State(state): State<AppState>,
    Query(query): Query<TmdbLookupQuery>,
) -> Result<Json<MovieResource>, ApiError> {
    let movie = state.metadata.get_movie(query.tmdb_id).await?;

    Ok(Json(MovieResource::from_metadata(&movie)))
}
