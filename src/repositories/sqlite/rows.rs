use sqlx::FromRow;

use crate::models::Movie;

#[derive(FromRow)]
pub struct UserRow {
    pub id: i64,
    pub identifier: String,
    pub username: String,
    pub password_hash: String,
}

#[derive(FromRow)]
pub struct MovieRow {
    pub id: i64,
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
    pub genres: String,
    pub monitored: bool,
    pub minimum_availability: String,
    pub has_file: bool,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: i64,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<MovieRow> for Movie {
    fn from(row: MovieRow) -> Self {
        Self {
            id: row.id,
            tmdb_id: row.tmdb_id,
            title: row.title,
            original_title: row.original_title,
            sort_title: row.sort_title,
            year: row.year,
            overview: row.overview,
            studio: row.studio,
            runtime: row.runtime,
            release_date: row.release_date,
            imdb_id: row.imdb_id,
            genres: serde_json::from_str(&row.genres).unwrap_or_default(),
            monitored: row.monitored,
            minimum_availability: row.minimum_availability,
            has_file: row.has_file,
            path: row.path,
            root_folder_path: row.root_folder_path,
            quality_profile_id: row.quality_profile_id,
            added: row.added,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}
