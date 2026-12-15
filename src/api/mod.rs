pub mod auth;
pub mod dto;
pub mod metadata;
pub mod movies;
pub mod queue;
pub mod system;

use axum::Router;
use axum::routing::{get, post};

use crate::AppState;

pub fn public_router() -> Router<AppState> {
    Router::new()
        .route("/auth/status", get(auth::status))
        .route("/auth/setup", post(auth::setup))
        .route("/auth/login", post(auth::login))
        .route("/auth/logout", post(auth::logout))
}

pub fn protected_router() -> Router<AppState> {
    Router::new()
        .route("/auth/me", get(auth::me))
        .route("/system/status", get(system::status))
        .route("/system/health", get(system::health))
        .route("/movie", get(movies::list).post(movies::create))
        .route(
            "/movie/{id}",
            get(movies::get).put(movies::update).delete(movies::delete),
        )
        .route("/metadata/search", get(metadata::search))
        .route("/metadata/status", get(metadata::status))
        .route("/metadata/movie/{tmdb_id}", get(metadata::movie))
        .route("/queue", get(queue::list))
        .route("/queue/{id}", get(queue::get).post(queue::reject))
}
