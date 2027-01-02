use async_trait::async_trait;
use sqlx::SqlitePool;

use super::map_sqlx;
use super::rows::IndexerRow;
use crate::models::Indexer;
use crate::repositories::RepositoryError;
use crate::repositories::indexers::{IndexerChanges, IndexerRepository, NewIndexer};

pub struct SqliteIndexerRepository {
    pool: SqlitePool,
}

impl SqliteIndexerRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl IndexerRepository for SqliteIndexerRepository {
    async fn list(&self) -> Result<Vec<Indexer>, RepositoryError> {
        let rows = sqlx::query_as::<_, IndexerRow>(
            "SELECT id, name, implementation, config_contract, enable_rss, enable_automatic_search, enable_interactive_search, priority, download_client_id, tags, fields, added, created_at, updated_at FROM indexer ORDER BY name COLLATE NOCASE, id",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(rows.into_iter().map(Indexer::from).collect())
    }

    async fn get(&self, id: i64) -> Result<Option<Indexer>, RepositoryError> {
        let row = sqlx::query_as::<_, IndexerRow>(
            "SELECT id, name, implementation, config_contract, enable_rss, enable_automatic_search, enable_interactive_search, priority, download_client_id, tags, fields, added, created_at, updated_at FROM indexer WHERE id = ?",
        )
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(row.map(Indexer::from))
    }

    async fn create(&self, indexer: NewIndexer) -> Result<Indexer, RepositoryError> {
        let tags = serde_json::to_string(&indexer.tags).unwrap_or_else(|_| "[]".to_string());
        let fields = serde_json::to_string(&indexer.fields).unwrap_or_else(|_| "[]".to_string());
        let row = sqlx::query_as::<_, IndexerRow>(
            "INSERT INTO indexer (name, implementation, config_contract, enable_rss, enable_automatic_search, enable_interactive_search, priority, download_client_id, tags, fields, added, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             RETURNING id, name, implementation, config_contract, enable_rss, enable_automatic_search, enable_interactive_search, priority, download_client_id, tags, fields, added, created_at, updated_at",
        )
        .bind(indexer.name)
        .bind(indexer.implementation)
        .bind(indexer.config_contract)
        .bind(indexer.enable_rss)
        .bind(indexer.enable_automatic_search)
        .bind(indexer.enable_interactive_search)
        .bind(indexer.priority)
        .bind(indexer.download_client_id)
        .bind(tags)
        .bind(fields)
        .bind(indexer.added)
        .bind(indexer.created_at)
        .bind(indexer.updated_at)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.into())
    }

    async fn update(
        &self,
        id: i64,
        changes: IndexerChanges,
        expected_fields: String,
        expected_updated_at: String,
    ) -> Result<Option<Indexer>, RepositoryError> {
        let tags = changes
            .tags
            .as_ref()
            .map(|tags| serde_json::to_string(tags).unwrap_or_else(|_| "[]".to_string()));
        let fields = changes
            .fields
            .as_ref()
            .map(|fields| serde_json::to_string(fields).unwrap_or_else(|_| "[]".to_string()));
        let row = sqlx::query_as::<_, IndexerRow>(
            "UPDATE indexer
             SET name = COALESCE(?, name),
                 implementation = COALESCE(?, implementation),
                 config_contract = COALESCE(?, config_contract),
                 enable_rss = COALESCE(?, enable_rss),
                 enable_automatic_search = COALESCE(?, enable_automatic_search),
                 enable_interactive_search = COALESCE(?, enable_interactive_search),
                 priority = COALESCE(?, priority),
                 download_client_id = COALESCE(?, download_client_id),
                 tags = COALESCE(?, tags),
                 fields = COALESCE(?, fields),
                 updated_at = ?
             WHERE id = ? AND fields = ? AND updated_at = ?
             RETURNING id, name, implementation, config_contract, enable_rss, enable_automatic_search, enable_interactive_search, priority, download_client_id, tags, fields, added, created_at, updated_at",
        )
        .bind(changes.name)
        .bind(changes.implementation)
        .bind(changes.config_contract)
        .bind(changes.enable_rss)
        .bind(changes.enable_automatic_search)
        .bind(changes.enable_interactive_search)
        .bind(changes.priority)
        .bind(changes.download_client_id)
        .bind(tags)
        .bind(fields)
        .bind(changes.updated_at)
        .bind(id)
        .bind(expected_fields)
        .bind(expected_updated_at)
        .fetch_optional(&self.pool)
        .await
        .map_err(map_sqlx)?;

        Ok(row.map(Indexer::from))
    }

    async fn delete(&self, id: i64) -> Result<bool, RepositoryError> {
        let result = sqlx::query("DELETE FROM indexer WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(map_sqlx)?;

        Ok(result.rows_affected() > 0)
    }
}
