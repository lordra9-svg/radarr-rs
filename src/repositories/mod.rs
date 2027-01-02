use async_trait::async_trait;

use crate::models::Movie;

pub mod auth;
pub mod indexers;
pub mod sqlite;

#[derive(Debug, thiserror::Error)]
pub enum RepositoryError {
    #[error("not found")]
    NotFound,
    #[error("conflict")]
    Conflict,
    #[error(transparent)]
    Internal(#[from] anyhow::Error),
}

pub struct NewMovie {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub sort_title: String,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub release_date: Option<String>,
    pub imdb_id: Option<String>,
    pub genres: Vec<String>,
    pub monitored: bool,
    pub minimum_availability: String,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: i64,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

pub struct MovieChanges {
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub sort_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub release_date: Option<String>,
    pub clear_release_date: bool,
    pub imdb_id: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: Option<i64>,
    pub updated_at: String,
}

#[async_trait]
pub trait MovieRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Movie>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Movie>, RepositoryError>;
    async fn get_by_tmdb_id(&self, tmdb_id: i64) -> Result<Option<Movie>, RepositoryError>;
    async fn create(&self, movie: NewMovie) -> Result<Movie, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: MovieChanges,
    ) -> Result<Option<Movie>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}
