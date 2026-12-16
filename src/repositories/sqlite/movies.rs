use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::MovieRow;
use crate::models::Movie;
use crate::repositories::{MovieChanges, MovieRepository, NewMovie, RepositoryError};

pub struct SqliteMovieRepository {
    pool: SqlitePool,
}

impl SqliteMovieRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl MovieRepository for SqliteMovieRepository {
    async fn list(&self) -> Result<Vec<Movie>, RepositoryError> {
        let rows = sqlx::query_as::<_, MovieRow>(
            "SELECT id, tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, has_file, path, root_folder_path, quality_profile_id, added, created_at, updated_at FROM movies ORDER BY sort_title COLLATE NOCASE, title COLLATE NOCASE",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Movie::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Movie>, RepositoryError> {
        let row = sqlx::query_as::<_, MovieRow>(
            "SELECT id, tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, has_file, path, root_folder_path, quality_profile_id, added, created_at, updated_at FROM movies WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Movie::from))
    }

    async fn get_by_tmdb_id(&self, tmdb_id: i64) -> Result<Option<Movie>, RepositoryError> {
        let row = sqlx::query_as::<_, MovieRow>(
            "SELECT id, tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, has_file, path, root_folder_path, quality_profile_id, added, created_at, updated_at FROM movies WHERE tmdb_id = ?",
        )
        .bind(tmdb_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Movie::from))
    }

    async fn create(&self, movie: NewMovie) -> Result<Movie, RepositoryError> {
        let genres = serde_json::to_string(&movie.genres).unwrap_or_else(|_| "[]".to_string());
        let row = sqlx::query_as::<_, MovieRow>(
            "INSERT INTO movies (tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, path, root_folder_path, quality_profile_id, added, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id, tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, has_file, path, root_folder_path, quality_profile_id, added, created_at, updated_at",
        )
        .bind(movie.tmdb_id)
        .bind(movie.title)
        .bind(movie.original_title)
        .bind(movie.sort_title)
        .bind(movie.year)
        .bind(movie.overview)
        .bind(movie.studio)
        .bind(movie.runtime)
        .bind(movie.release_date)
        .bind(movie.imdb_id)
        .bind(genres)
        .bind(movie.monitored)
        .bind(movie.minimum_availability)
        .bind(movie.path)
        .bind(movie.root_folder_path)
        .bind(movie.quality_profile_id)
        .bind(movie.added)
        .bind(movie.created_at)
        .bind(movie.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: i64,
        changes: MovieChanges,
    ) -> Result<Option<Movie>, RepositoryError> {
        let genres = changes
            .genres
            .as_ref()
            .map(|genres| serde_json::to_string(genres).unwrap_or_else(|_| "[]".to_string()));
        let row = sqlx::query_as::<_, MovieRow>(
            "UPDATE movies
             SET title = COALESCE(?, title),
                 original_title = COALESCE(?, original_title),
                 sort_title = COALESCE(?, sort_title),
                 year = COALESCE(?, year),
                 overview = COALESCE(?, overview),
                 studio = COALESCE(?, studio),
                 runtime = COALESCE(?, runtime),
                 release_date = CASE WHEN ? THEN NULL ELSE COALESCE(?, release_date) END,
                 imdb_id = COALESCE(?, imdb_id),
                 genres = COALESCE(?, genres),
                 monitored = COALESCE(?, monitored),
                 minimum_availability = COALESCE(?, minimum_availability),
                 path = COALESCE(?, path),
                 root_folder_path = COALESCE(?, root_folder_path),
                 quality_profile_id = COALESCE(?, quality_profile_id),
                 updated_at = ?
             WHERE id = ?
             RETURNING id, tmdb_id, title, original_title, sort_title, year, overview, studio, runtime, release_date, imdb_id, genres, monitored, minimum_availability, has_file, path, root_folder_path, quality_profile_id, added, created_at, updated_at",
        )
        .bind(changes.title)
        .bind(changes.original_title)
        .bind(changes.sort_title)
        .bind(changes.year)
        .bind(changes.overview)
        .bind(changes.studio)
        .bind(changes.runtime)
        .bind(changes.clear_release_date)
        .bind(changes.release_date)
        .bind(changes.imdb_id)
        .bind(genres)
        .bind(changes.monitored)
        .bind(changes.minimum_availability)
        .bind(changes.path)
        .bind(changes.root_folder_path)
        .bind(changes.quality_profile_id)
        .bind(changes.updated_at)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Movie::from))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM movies WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
