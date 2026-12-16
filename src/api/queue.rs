use axum::Json;
use axum::extract::Query;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueQuery {
    pub page: Option<i32>,
    pub page_size: Option<i32>,
    pub sort_key: Option<String>,
    pub sort_direction: Option<String>,
}

pub async fn list(Query(query): Query<QueueQuery>) -> Json<Value> {
    Json(json!({
        "page": query.page.unwrap_or(1),
        "pageSize": query.page_size.unwrap_or(10),
        "sortKey": query.sort_key,
        "sortDirection": query.sort_direction.unwrap_or_else(|| "descending".to_string()),
        "totalRecords": 0,
        "records": []
    }))
}
