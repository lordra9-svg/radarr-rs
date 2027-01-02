pub mod auth;
pub mod dto;
pub mod indexer_resource;
pub mod indexers;
pub mod movie_resource;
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
        .route("/movie", get(movies::list).post(movies::create))
        .route("/movie/lookup", get(movies::lookup))
        .route("/movie/lookup/tmdb", get(movies::lookup_tmdb))
        .route(
            "/movie/{id}",
            get(movies::get).put(movies::update).delete(movies::delete),
        )
        .route("/indexer", get(indexers::list).post(indexers::create))
        .route("/indexer/schema", get(indexers::schema))
        .route("/indexer/test", post(indexers::test))
        .route(
            "/indexer/{id}",
            get(indexers::get)
                .put(indexers::update)
                .delete(indexers::delete),
        )
        .route("/queue", get(queue::list))
}
