use serde::Serialize;
use serde_json::Value;

use crate::models::{Indexer, IndexerField};
use crate::services::indexers::{mask_fields, protocol_for};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexerResource {
    pub id: i64,
    pub name: String,
    pub fields: Vec<IndexerField>,
    pub implementation_name: String,
    pub implementation: String,
    pub config_contract: String,
    pub info_link: String,
    pub tags: Vec<i64>,
    pub presets: Vec<Value>,
    pub enable_rss: bool,
    pub enable_automatic_search: bool,
    pub enable_interactive_search: bool,
    pub supports_rss: bool,
    pub supports_search: bool,
    pub protocol: String,
    pub priority: i32,
    pub download_client_id: i64,
    pub added: String,
}

impl IndexerResource {
    pub fn from_indexer(indexer: &Indexer) -> Self {
        Self {
            id: indexer.id,
            name: indexer.name.clone(),
            fields: mask_fields(&indexer.fields),
            implementation_name: indexer.implementation.clone(),
            implementation: indexer.implementation.clone(),
            config_contract: indexer.config_contract.clone(),
            info_link: String::new(),
            tags: indexer.tags.clone(),
            presets: Vec::new(),
            enable_rss: indexer.enable_rss,
            enable_automatic_search: indexer.enable_automatic_search,
            enable_interactive_search: indexer.enable_interactive_search,
            supports_rss: true,
            supports_search: true,
            protocol: protocol_for(&indexer.implementation, &indexer.config_contract).to_string(),
            priority: indexer.priority,
            download_client_id: indexer.download_client_id,
            added: indexer.added.clone(),
        }
    }
}
