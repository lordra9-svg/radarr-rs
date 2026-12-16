use serde::Serialize;
use serde_json::Value;

use crate::metadata::{MetadataMovie, MetadataSearchResult};
use crate::models::Movie;
use crate::services::movies::{clean_title, parse_release_date, sort_title};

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
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub overview: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_date: Option<String>,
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
        let minimum_availability = display_minimum_availability(&movie.minimum_availability);
        let status = release_status(movie.release_date.as_deref());
        let is_available = meets_minimum_availability(status, &minimum_availability);

        Self {
            id: Some(movie.id),
            title: movie.title.clone(),
            original_title: movie.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: movie.sort_title.clone(),
            size_on_disk: Some(0),
            status: status.to_string(),
            overview: movie.overview.clone(),
            release_date: movie.release_date.clone(),
            images: Vec::new(),
            year: movie.year.unwrap_or(0),
            studio: movie.studio.clone(),
            path: movie.path.clone(),
            quality_profile_id: movie.quality_profile_id,
            has_file: Some(movie.has_file),
            movie_file_id: 0,
            monitored: movie.monitored,
            minimum_availability,
            is_available,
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
        let minimum_availability = "released".to_string();
        let status = release_status(result.release_date.as_deref());
        let is_available = meets_minimum_availability(status, &minimum_availability);

        Self {
            id: None,
            title: result.title.clone(),
            original_title: result.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: sort_title(&result.title),
            size_on_disk: None,
            status: status.to_string(),
            overview: result.overview.clone(),
            release_date: result.release_date.clone(),
            images: Vec::new(),
            year: result.year.unwrap_or(0),
            studio: None,
            path: None,
            quality_profile_id: 0,
            has_file: None,
            movie_file_id: 0,
            monitored: true,
            minimum_availability,
            is_available,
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
        let minimum_availability = "released".to_string();
        let status = release_status(movie.release_date.as_deref());
        let is_available = meets_minimum_availability(status, &minimum_availability);

        Self {
            id: None,
            title: movie.title.clone(),
            original_title: movie.original_title.clone(),
            alternate_titles: Vec::new(),
            secondary_year_source_id: 0,
            sort_title: sort_title(&movie.title),
            size_on_disk: None,
            status: status.to_string(),
            overview: movie.overview.clone(),
            release_date: movie.release_date.clone(),
            images: Vec::new(),
            year: movie.year.unwrap_or(0),
            studio: movie.studio.clone(),
            path: None,
            quality_profile_id: 0,
            has_file: None,
            movie_file_id: 0,
            monitored: true,
            minimum_availability,
            is_available,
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

fn display_minimum_availability(value: &str) -> String {
    if value.eq_ignore_ascii_case("preDB") {
        "released".to_string()
    } else {
        value.to_string()
    }
}

fn release_status(release_date: Option<&str>) -> &'static str {
    let Some(release_date) = release_date.and_then(parse_release_date) else {
        return "tba";
    };
    let now = time::OffsetDateTime::now_utc();
    let today = time::Date::from_calendar_date(now.year(), now.month(), now.day());

    if today.is_ok_and(|today| release_date <= today) {
        "released"
    } else {
        "announced"
    }
}

fn meets_minimum_availability(status: &str, minimum_availability: &str) -> bool {
    fn rank(value: &str) -> u8 {
        match value {
            "tba" => 0,
            "announced" => 1,
            "inCinemas" => 2,
            "released" => 3,
            _ => 0,
        }
    }

    rank(status) >= rank(minimum_availability)
}

fn folder_name(title: &str, year: Option<i32>) -> String {
    match year {
        Some(year) if year > 0 => format!("{title} ({year})"),
        _ => title.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_status_uses_release_date() {
        assert_eq!(release_status(Some("1999-03-30")), "released");
        assert_eq!(release_status(Some("2999-01-01")), "announced");
        assert_eq!(release_status(None), "tba");
        assert_eq!(release_status(Some("0")), "tba");
        assert_eq!(release_status(Some("1999-99-99")), "tba");
    }

    #[test]
    fn availability_follows_release_status_order() {
        assert!(meets_minimum_availability("released", "released"));
        assert!(meets_minimum_availability("released", "announced"));
        assert!(!meets_minimum_availability("announced", "released"));
        assert!(!meets_minimum_availability("tba", "announced"));
    }
}
