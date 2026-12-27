use async_trait::async_trait;

use super::RepositoryError;
use crate::models::{Indexer, IndexerField};

pub struct NewIndexer {
    pub name: String,
    pub implementation: String,
    pub config_contract: String,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub priority: i32,
    pub download_client_id: i64,
    pub tags: Vec<i64>,
    pub fields: Vec<IndexerField>,
    pub added: String,
    pub created_at: String,
    pub updated_at: String,
}

pub struct IndexerChanges {
    pub name: Option<String>,
    pub implementation: Option<String>,
    pub config_contract: Option<String>,
    pub enable_rss: Option<bool>,
    pub enable_automatic_search: Option<bool>,
    pub enable_interactive_search: Option<bool>,
    pub priority: Option<i32>,
    pub download_client_id: Option<i64>,
    pub tags: Option<Vec<i64>>,
    pub fields: Option<Vec<IndexerField>>,
    pub updated_at: String,
}

#[async_trait]
pub trait IndexerRepository: Send + Sync {
    async fn list(&self) -> Result<Vec<Indexer>, RepositoryError>;
    async fn get(&self, id: i64) -> Result<Option<Indexer>, RepositoryError>;
    async fn create(&self, indexer: NewIndexer) -> Result<Indexer, RepositoryError>;
    async fn update(
        &self,
        id: i64,
        changes: IndexerChanges,
        expected_fields: String,
        expected_updated_at: String,
    ) -> Result<Option<Indexer>, RepositoryError>;
    async fn delete(&self, id: i64) -> Result<bool, RepositoryError>;
}
