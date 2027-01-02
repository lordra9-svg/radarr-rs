use async_trait::async_trait;
use serde::{Deserialize, Serialize};

pub mod tmdb;

#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    #[error("metadata provider is not configured")]
    NotConfigured,
    #[error("metadata request failed: {0}")]
    Request(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataSearchResult {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub release_date: Option<String>,
    pub overview: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataMovie {
    pub tmdb_id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub year: Option<i32>,
    pub overview: Option<String>,
    pub studio: Option<String>,
    pub runtime: Option<i32>,
    pub release_date: Option<String>,
    pub imdb_id: Option<String>,
    pub genres: Vec<String>,
}

#[async_trait]
pub trait MetadataProvider: Send + Sync {
    fn name(&self) -> &'static str {
        "unconfigured"
    }

    fn is_configured(&self) -> bool {
        false
    }

    async fn search(&self, query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError>;
    async fn get_movie(&self, tmdb_id: i64) -> Result<MetadataMovie, MetadataError>;
}

pub struct UnconfiguredMetadataProvider;

#[async_trait]
impl MetadataProvider for UnconfiguredMetadataProvider {
    async fn search(&self, _query: &str) -> Result<Vec<MetadataSearchResult>, MetadataError> {
        Err(MetadataError::NotConfigured)
    }

    async fn get_movie(&self, _tmdb_id: i64) -> Result<MetadataMovie, MetadataError> {
        Err(MetadataError::NotConfigured)
    }
}
