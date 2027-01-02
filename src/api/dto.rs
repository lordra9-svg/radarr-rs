use serde::{Deserialize, Deserializer};
use serde_json::Value;

use crate::services::indexers::IndexerInput as ServiceIndexerInput;
use crate::services::movies::{CreateMovieInput, UpdateMovieInput};

fn deserialize_double_option<'de, D>(deserializer: D) -> Result<Option<Option<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<String>::deserialize(deserializer).map(Some)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovieInput {
    pub id: Option<i64>,
    pub tmdb_id: Option<i64>,
    pub title: Option<String>,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    #[serde(default, deserialize_with = "deserialize_double_option")]
    pub release_date: Option<Option<String>>,
    pub imdb_id: Option<String>,
    pub genres: Option<Vec<String>>,
    pub monitored: Option<bool>,
    pub minimum_availability: Option<String>,
    pub path: Option<String>,
    pub root_folder_path: Option<String>,
    pub quality_profile_id: Option<i64>,
}

impl MovieInput {
    pub fn into_create(self) -> CreateMovieInput {
        CreateMovieInput {
            tmdb_id: self.tmdb_id.unwrap_or(0),
            title: self.title.unwrap_or_default(),
            original_title: self.original_title,
            year: self.year,
            overview: self.overview,
            studio: self.studio,
            runtime: self.runtime,
            release_date: self.release_date.flatten(),
            imdb_id: self.imdb_id,
            genres: self.genres,
            monitored: self.monitored,
            minimum_availability: self.minimum_availability,
            path: self.path,
            root_folder_path: self.root_folder_path,
            quality_profile_id: self.quality_profile_id,
        }
    }

    pub fn into_update(self) -> UpdateMovieInput {
        UpdateMovieInput {
            title: self.title,
            original_title: self.original_title,
            year: self.year,
            overview: self.overview,
            studio: self.studio,
            runtime: self.runtime,
            release_date: self.release_date,
            imdb_id: self.imdb_id,
            genres: self.genres,
            monitored: self.monitored,
            minimum_availability: self.minimum_availability,
            path: self.path,
            root_folder_path: self.root_folder_path,
            quality_profile_id: self.quality_profile_id,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerInput {
    pub id: Option<i64>,
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i32>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Value>,
}

impl IndexerInput {
    pub fn into_service(self) -> ServiceIndexerInput {
        ServiceIndexerInput {
            id: self.id,
            name: self.name,
            implementation: self.implementation,
            config_contract: self.config_contract,
            enable_rss: self.enable_rss,
            enable_automatic_search: self.enable_automatic_search,
            enable_interactive_search: self.enable_interactive_search,
            priority: self.priority,
            download_client_id: self.download_client_id,
            tags: self.tags,
            fields: self.fields,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListMoviesQuery {
    pub tmdb_id: Option<i64>,
}
