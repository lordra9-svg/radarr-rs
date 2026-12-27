mod auth;
mod indexers;
mod movies;
mod rows;

pub use auth::SqliteAuthRepository;
pub use indexers::SqliteIndexerRepository;
pub use movies::SqliteMovieRepository;

use crate::repositories::RepositoryError;

pub(crate) fn map_sqlx(error: sqlx::Error) -> RepositoryError {
    match &error {
        sqlx::Error::RowNotFound => RepositoryError::NotFound,
        sqlx::Error::Database(database_error) if database_error.is_unique_violation() => {
            RepositoryError::Conflict
        }
        _ => RepositoryError::Internal(error.into()),
    }
}
