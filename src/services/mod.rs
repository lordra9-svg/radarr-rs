pub mod auth;
pub mod metadata;
pub mod movies;

pub use auth::{AuthService, AuthStatus, AuthUser};
pub use metadata::MetadataService;
pub use movies::MovieService;

use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::repositories::RepositoryError;

#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("bad request: {0}")]
    BadRequest(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

impl From<RepositoryError> for ServiceError {
    fn from(error: RepositoryError) -> Self {
        match error {
            RepositoryError::NotFound => Self::NotFound("record not found".to_string()),
            RepositoryError::Conflict => Self::Conflict("record already exists".to_string()),
            RepositoryError::Internal(error) => Self::Internal(error),
        }
    }
}

pub fn now_rfc3339() -> String {
    OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .unwrap_or_default()
}
