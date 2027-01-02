pub mod api;
pub mod bootstrap;
pub mod config;
pub mod dates;
pub mod db;
pub mod error;
pub mod languages;
pub mod media;
pub mod metadata;
pub mod models;
pub mod naming;
pub mod parser;
pub mod paths;
pub mod repositories;
pub mod services;
pub mod state;
pub mod url;

use axum::Router;
use axum::middleware;
use tower_http::trace::TraceLayer;

pub use state::AppState;

pub fn build_app(state: AppState) -> Router {
    let protected = api::protected_router().layer(middleware::from_fn_with_state(
        state.clone(),
        api::auth::require_auth,
    ));

    Router::new()
        .route("/health", axum::routing::get(api::system::health))
        .nest("/api/v3", api::public_router().merge(protected))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
