use serde::Serialize;
use serde_json::Value;

use crate::metadata::{MetadataMovie, MetadataSearchResult};
use crate::models::Movie;
use crate::services::movies::{clean_title, sort_title};

#[derive(Debug, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct MovieStatisticsResource {
    pub movie_file_count: i32,
    pub size_on_disk: i64,
    pub release_groups: Vec<String>,
    pub movie_file_qualities: Vec<Value>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieResource {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_title: Option<String>,
    pub alternate_titles: Vec<Value>,
    pub secondary_year_source_id: i32,
    pub sort_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_on_disk: Option<i64>,
    pub status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    pub images: Vec<Value>,
    pub year: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub studio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    pub quality_profile_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_file: Option<bool>,
    pub movie_file_id: i64,
    pub monitored: bool,
    pub minimum_availability: String,
    pub is_available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder_name: Option<String>,
    pub runtime: i32,
    pub clean_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub imdb_id: Option<String>,
    pub tmdb_id: i64,
    pub title_slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_folder_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub folder: Option<String>,
    pub genres: Vec<String>,
    pub keywords: Vec<String>,
    pub tags: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub added: Option<String>,
    pub popularity: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_search_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub statistics: Option<MovieStatisticsResource>,
}

impl MovieResource {
    pub fn from_movie(movie: &Movie) -> Self {
        let folder = folder_name(&movie.title, movie.year);

        Self {
            id: Some(movie.id),
            title: movie.title.clone(),
            original_title: movie.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: movie.sort_title.clone(),
            size_on_disk: Some(0),
            status: "released",
            overview: movie.overview.clone(),
            images: Vec::new(),
            year: movie.year.unwrap_or(0),
            studio: movie.studio.clone(),
            path: movie.path.clone(),
            quality_profile_id: movie.quality_profile_id,
            has_file: Some(movie.has_file),
            movie_file_id: 0,
            monitored: movie.monitored,
            minimum_availability: movie.minimum_availability.clone(),
            is_available: meets_minimum_availability(&movie.minimum_availability),
            folder_name: Some(folder.clone()),
            runtime: movie.runtime.unwrap_or(0),
            clean_title: clean_title(&movie.title),
            imdb_id: movie.imdb_id.clone(),
            tmdb_id: movie.tmdb_id,
            title_slug: movie.tmdb_id.to_string(),
            root_folder_path: movie.root_folder_path.clone(),
            folder: Some(folder),
            genres: movie.genres.clone(),
            keywords: Vec::new(),
            tags: Vec::new(),
            added: Some(movie.added.clone()),
            popularity: 0.0,
            last_search_time: None,
            statistics: Some(MovieStatisticsResource::default()),
        }
    }

    pub fn from_search(result: &MetadataSearchResult) -> Self {
        let folder = folder_name(&result.title, result.year);

        Self {
            id: None,
            title: result.title.clone(),
            original_title: result.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: sort_title(&result.title),
            size_on_disk: None,
            status: "released",
            overview: result.overview.clone(),
            images: Vec::new(),
            year: result.year.unwrap_or(0),
            studio: None,
            path: None,
            quality_profile_id: 0,
            has_file: None,
            movie_file_id: 0,
            monitored: true,
            minimum_availability: "released".to_string(),
            is_available: meets_minimum_availability("released"),
            folder_name: Some(folder.clone()),
            runtime: 0,
            clean_title: clean_title(&result.title),
            imdb_id: None,
            tmdb_id: result.tmdb_id,
            title_slug: result.tmdb_id.to_string(),
            root_folder_path: None,
            folder: Some(folder),
            genres: Vec::new(),
            keywords: Vec::new(),
            tags: Vec::new(),
            added: None,
            popularity: 0.0,
            last_search_time: None,
            statistics: None,
        }
    }

    pub fn from_metadata(movie: &MetadataMovie) -> Self {
        let folder = folder_name(&movie.title, movie.year);

        Self {
            id: None,
            title: movie.title.clone(),
            original_title: movie.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: sort_title(&movie.title),
            size_on_disk: None,
            status: "released",
            overview: movie.overview.clone(),
            images: Vec::new(),
            year: movie.year.unwrap_or(0),
            studio: movie.studio.clone(),
            path: None,
            quality_profile_id: 0,
            has_file: None,
            movie_file_id: 0,
            monitored: true,
            minimum_availability: "released".to_string(),
            is_available: meets_minimum_availability("released"),
            folder_name: Some(folder.clone()),
            runtime: movie.runtime.unwrap_or(0),
            clean_title: clean_title(&movie.title),
            imdb_id: movie.imdb_id.clone(),
            tmdb_id: movie.tmdb_id,
            title_slug: movie.tmdb_id.to_string(),
            root_folder_path: None,
            folder: Some(folder),
            genres: movie.genres.clone(),
            keywords: Vec::new(),
            tags: Vec::new(),
            added: None,
            popularity: 0.0,
            last_search_time: None,
            statistics: None,
        }
    }
}

fn meets_minimum_availability(minimum_availability: &str) -> bool {
    fn rank(value: &str) -> u8 {
        match value {
            "tba" => 0,
            "announced" => 1,
            "inCinemas" => 2,
            "released" => 3,
            _ => 0,
        }
    }

    rank("released") >= rank(minimum_availability)
}

fn folder_name(title: &str, year: Option<i32>) -> String {
    match year {
        Some(year) if year > 0 => format!("{title} ({year})"),
        _ => title.to_string(),
    }
}
