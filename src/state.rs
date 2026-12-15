use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AuthService, MetadataService, MovieService};

#[derive(Clone)]
pub struct AppState {
    pub movies: Arc<MovieService>,
    pub metadata: Arc<MetadataService>,
    pub auth: Arc<AuthService>,
    pub started_at: OffsetDateTime,
}

impl AppState {
    pub fn new(
        movies: Arc<MovieService>,
        metadata: Arc<MetadataService>,
        auth: Arc<AuthService>,
        started_at: OffsetDateTime,
    ) -> Self {
        Self {
            movies,
            metadata,
            auth,
            started_at,
        }
    }
}
