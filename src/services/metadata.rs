use std::sync::Arc;

use serde::Serialize;

use super::ServiceError;
use crate::metadata::{MetadataError, MetadataMovie, MetadataProvider, MetadataSearchResult};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MetadataStatus {
    pub configured: bool,
    pub provider: &'static str,
    pub planned: bool,
}

pub struct MetadataService {
    provider: Arc<dyn MetadataProvider>,
}

impl MetadataService {
    pub fn new(provider: Arc<dyn MetadataProvider>) -> Self {
        Self { provider }
    }

    pub fn status(&self) -> MetadataStatus {
        MetadataStatus {
            configured: self.provider.is_configured(),
            provider: self.provider.name(),
            planned: !self.provider.is_configured(),
        }
    }

    pub async fn search(&self, query: &str) -> Result<Vec<MetadataSearchResult>, ServiceError> {
        let query = query.trim();

        if query.is_empty() {
            return Err(ServiceError::BadRequest("q is required".to_string()));
        }

        match self.provider.search(query).await {
            Ok(results) => Ok(results),
            Err(MetadataError::NotConfigured) => Err(ServiceError::NotImplemented(
                "metadata provider is not configured".to_string(),
            )),
            Err(error) => Err(ServiceError::Internal(anyhow::anyhow!(error))),
        }
    }

    pub async fn get_movie(&self, tmdb_id: i64) -> Result<MetadataMovie, ServiceError> {
        if tmdb_id <= 0 {
            return Err(ServiceError::BadRequest(
                "tmdbId must be greater than 0".to_string(),
            ));
        }

        match self.provider.get_movie(tmdb_id).await {
            Ok(movie) => Ok(movie),
            Err(MetadataError::NotConfigured) => Err(ServiceError::NotImplemented(
                "metadata provider is not configured".to_string(),
            )),
            Err(error) => Err(ServiceError::Internal(anyhow::anyhow!(error))),
        }
    }
}
