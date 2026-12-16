use std::sync::Arc;

use time::OffsetDateTime;

use crate::services::{AuthService, MetadataService, MovieService};

#[derive(Clone)]
pub struct AppState {
    pub movies: Arc<MovieService>,
    pub metadata: Arc<MetadataService>,
    pub auth: Arc<AuthService>,
    pub started_at: OffsetDateTime,
    pub migration_version: i32,
}

impl AppState {
    pub fn new(
        movies: Arc<MovieService>,
        metadata: Arc<MetadataService>,
        auth: Arc<AuthService>,
        started_at: OffsetDateTime,
        migration_version: i32,
    ) -> Self {
        Self {
            movies,
            metadata,
            auth,
            started_at,
            migration_version,
        }
    }
}
