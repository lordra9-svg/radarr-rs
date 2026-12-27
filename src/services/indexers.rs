use std::collections::HashSet;
use std::sync::Arc;

use serde_json::Value;

use super::ServiceError;
use super::ValidationError;
use super::now_rfc3339;
use crate::models::{Indexer, IndexerField};
use crate::repositories::RepositoryError;
use crate::repositories::indexers::{IndexerChanges, IndexerRepository, NewIndexer};

pub const MASKED_VALUE: &str = "********";
const MAX_NAME_LENGTH: usize = 200;
const MAX_IMPLEMENTATION_LENGTH: usize = 100;
const MAX_CONFIG_CONTRACT_LENGTH: usize = 100;
const MAX_FIELD_NAME_LENGTH: usize = 100;
const MAX_FIELDS: usize = 200;
const DEFAULT_PRIORITY: i32 = 25;

#[derive(Debug, Default, Clone)]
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

pub struct IndexerService {
    repository: Arc<dyn IndexerRepository>,
}

impl IndexerService {
    pub fn new(repository: Arc<dyn IndexerRepository>) -> Self {
        Self { repository }
    }

    pub async fn list(&self) -> Result<Vec<Indexer>, ServiceError> {
        Ok(self.repository.list().await?)
    }

    pub async fn get(&self, id: i64) -> Result<Indexer, ServiceError> {
        self.repository
            .get(id)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("indexer {id}")))
    }

    pub async fn create(&self, input: IndexerInput) -> Result<Indexer, ServiceError> {
        let new_indexer = self.validate_create(input).await?;

        match self.repository.create(new_indexer).await {
            Ok(indexer) => Ok(indexer),
            Err(RepositoryError::Conflict) => {
                Err(ServiceError::Validation(vec![ValidationError::new(
                    "name",
                    "An indexer with this name already exists",
                )]))
            }
            Err(error) => Err(error.into()),
        }
    }

    pub async fn update(&self, id: i64, input: IndexerInput) -> Result<Indexer, ServiceError> {
        let existing = self.get(id).await?;
        let changes = self.validate_update(&existing, input).await?;

        self.repository
            .update(id, changes)
            .await?
            .ok_or_else(|| ServiceError::NotFound(format!("indexer {id}")))
    }

    pub async fn delete(&self, id: i64) -> Result<(), ServiceError> {
        if !self.repository.delete(id).await? {
            return Err(ServiceError::NotFound(format!("indexer {id}")));
        }

        Ok(())
    }

    pub async fn test(&self, input: IndexerInput) -> Result<Indexer, ServiceError> {
        let requested_id = input.id.unwrap_or(0);

        if let Some(id) = input.id.filter(|id| *id > 0)
            && let Some(existing) = self.repository.get(id).await?
        {
            let changes = self.validate_update(&existing, input).await?;
            return Ok(apply_changes(&existing, changes));
        }

        let new_indexer = self.validate_create(input).await?;

        Ok(Indexer {
            id: requested_id,
            name: new_indexer.name,
            implementation: new_indexer.implementation,
            config_contract: new_indexer.config_contract,
            enable_rss: new_indexer.enable_rss,
            enable_automatic_search: new_indexer.enable_automatic_search,
            enable_interactive_search: new_indexer.enable_interactive_search,
            priority: new_indexer.priority,
            download_client_id: new_indexer.download_client_id,
            tags: new_indexer.tags,
            fields: new_indexer.fields,
            added: new_indexer.added,
            created_at: new_indexer.created_at,
            updated_at: new_indexer.updated_at,
        })
    }

    pub fn schema(&self) -> Vec<Indexer> {
        vec![
            schema_template("Newznab", "NewznabSettings"),
            schema_template("Torznab", "TorznabSettings"),
        ]
    }

    async fn name_taken(&self, name: &str, exclude_id: Option<i64>) -> Result<bool, ServiceError> {
        Ok(self.repository.list().await?.iter().any(|indexer| {
            Some(indexer.id) != exclude_id && indexer.name.eq_ignore_ascii_case(name)
        }))
    }

    async fn validate_create(&self, input: IndexerInput) -> Result<NewIndexer, ServiceError> {
        let mut errors = Vec::new();

        let name = match input.name.as_deref() {
            Some(value) => match validate_name(value) {
                Ok(name) => {
                    if self.name_taken(&name, None).await? {
                        errors.push(
                            ValidationError::new(
                                "name",
                                "An indexer with this name already exists",
                            )
                            .with_attempted(name.clone()),
                        );
                    }
                    Some(name)
                }
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => {
                errors.push(ValidationError::new("name", "Name is required"));
                None
            }
        };

        let implementation = match input.implementation.as_deref() {
            Some(value) => match validate_implementation(value) {
                Ok(implementation) => Some(implementation),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => {
                errors.push(ValidationError::new(
                    "implementation",
                    "Implementation is required",
                ));
                None
            }
        };

        let config_contract = match input.config_contract.as_deref() {
            Some(value) => match validate_config_contract(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => implementation
                .as_ref()
                .map(|implementation| format!("{implementation}Settings")),
        };

        let priority = match input.priority {
            Some(value) => match validate_priority(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => Some(DEFAULT_PRIORITY),
        };

        let tags = match input.tags {
            Some(tags) => match validate_tags(tags) {
                Ok(tags) => Some(tags),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => Some(Vec::new()),
        };

        let fields = match input.fields {
            Some(value) => match parse_fields(&value) {
                Ok(mut fields) => {
                    errors.extend(reject_masked_placeholders(&mut fields));
                    Some(fields)
                }
                Err(field_errors) => {
                    errors.extend(field_errors);
                    None
                }
            },
            None => Some(Vec::new()),
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        let (
            Some(name),
            Some(implementation),
            Some(config_contract),
            Some(priority),
            Some(tags),
            Some(fields),
        ) = (
            name,
            implementation,
            config_contract,
            priority,
            tags,
            fields,
        )
        else {
            return Err(ServiceError::Internal(anyhow::anyhow!(
                "indexer validation state was incomplete"
            )));
        };

        let now = now_rfc3339();

        Ok(NewIndexer {
            name,
            implementation,
            config_contract,
            enable_rss: input.enable_rss.unwrap_or(true),
            enable_automatic_search: input.enable_automatic_search.unwrap_or(true),
            enable_interactive_search: input.enable_interactive_search.unwrap_or(true),
            priority,
            download_client_id: input.download_client_id.unwrap_or(0),
            tags,
            fields,
            added: now.clone(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    async fn validate_update(
        &self,
        existing: &Indexer,
        input: IndexerInput,
    ) -> Result<IndexerChanges, ServiceError> {
        let mut errors = Vec::new();

        let name = match input.name.as_deref() {
            Some(value) => match validate_name(value) {
                Ok(name) => {
                    if self.name_taken(&name, Some(existing.id)).await? {
                        errors.push(
                            ValidationError::new(
                                "name",
                                "An indexer with this name already exists",
                            )
                            .with_attempted(name.clone()),
                        );
                        None
                    } else {
                        Some(name)
                    }
                }
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let implementation = match input.implementation.as_deref() {
            Some(value) => match validate_implementation(value) {
                Ok(implementation) => Some(implementation),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let config_contract = match input.config_contract.as_deref() {
            Some(value) => match validate_config_contract(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let priority = match input.priority {
            Some(value) => match validate_priority(value) {
                Ok(value) => Some(value),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let tags = match input.tags {
            Some(tags) => match validate_tags(tags) {
                Ok(tags) => Some(tags),
                Err(error) => {
                    errors.push(error);
                    None
                }
            },
            None => None,
        };

        let fields = match input.fields {
            Some(value) => match parse_fields(&value) {
                Ok(mut fields) => {
                    errors.extend(resolve_masked_fields(&mut fields, &existing.fields));
                    Some(fields)
                }
                Err(field_errors) => {
                    errors.extend(field_errors);
                    None
                }
            },
            None => None,
        };

        if !errors.is_empty() {
            return Err(ServiceError::Validation(errors));
        }

        Ok(IndexerChanges {
            name,
            implementation,
            config_contract,
            enable_rss: input.enable_rss,
            enable_automatic_search: input.enable_automatic_search,
            enable_interactive_search: input.enable_interactive_search,
            priority,
            download_client_id: input.download_client_id,
            tags,
            fields,
            updated_at: now_rfc3339(),
        })
    }
}

pub fn is_secret_field(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();

    lower == "apikey"
        || ["apikey", "password", "token", "secret"]
            .iter()
            .any(|needle| lower.contains(needle))
}

pub fn mask_field_value(name: &str, value: &Value) -> Value {
    if is_secret_field(name) && value.as_str().is_some_and(|text| !text.is_empty()) {
        Value::String(MASKED_VALUE.to_string())
    } else {
        value.clone()
    }
}

pub fn mask_fields(fields: &[IndexerField]) -> Vec<IndexerField> {
    fields
        .iter()
        .map(|field| IndexerField {
            order: field.order,
            name: field.name.clone(),
            value: mask_field_value(&field.name, &field.value),
        })
        .collect()
}

pub fn protocol_for(implementation: &str, config_contract: &str) -> &'static str {
    if implementation.eq_ignore_ascii_case("torznab") {
        "torrent"
    } else if implementation.eq_ignore_ascii_case("newznab") {
        "usenet"
    } else if config_contract.to_ascii_lowercase().contains("torznab") {
        "torrent"
    } else {
        "usenet"
    }
}

fn apply_changes(existing: &Indexer, changes: IndexerChanges) -> Indexer {
    Indexer {
        id: existing.id,
        name: changes.name.unwrap_or_else(|| existing.name.clone()),
        implementation: changes
            .implementation
            .unwrap_or_else(|| existing.implementation.clone()),
        config_contract: changes
            .config_contract
            .unwrap_or_else(|| existing.config_contract.clone()),
        enable_rss: changes.enable_rss.unwrap_or(existing.enable_rss),
        enable_automatic_search: changes
            .enable_automatic_search
            .unwrap_or(existing.enable_automatic_search),
        enable_interactive_search: changes
            .enable_interactive_search
            .unwrap_or(existing.enable_interactive_search),
        priority: changes.priority.unwrap_or(existing.priority),
        download_client_id: changes
            .download_client_id
            .unwrap_or(existing.download_client_id),
        tags: changes.tags.unwrap_or_else(|| existing.tags.clone()),
        fields: changes.fields.unwrap_or_else(|| existing.fields.clone()),
        added: existing.added.clone(),
        created_at: existing.created_at.clone(),
        updated_at: changes.updated_at,
    }
}

fn canonical_implementation(value: &str) -> String {
    let trimmed = value.trim();

    if trimmed.eq_ignore_ascii_case("newznab") {
        "Newznab".to_string()
    } else if trimmed.eq_ignore_ascii_case("torznab") {
        "Torznab".to_string()
    } else {
        trimmed.to_string()
    }
}

fn validate_name(value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::new("name", "Name is required"));
    }
    if trimmed.chars().count() > MAX_NAME_LENGTH {
        return Err(ValidationError::new(
            "name",
            format!("Name must be {MAX_NAME_LENGTH} characters or fewer"),
        ));
    }

    Ok(trimmed.to_string())
}

fn validate_implementation(value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::new(
            "implementation",
            "Implementation is required",
        ));
    }
    if trimmed.chars().count() > MAX_IMPLEMENTATION_LENGTH {
        return Err(ValidationError::new(
            "implementation",
            format!("Implementation must be {MAX_IMPLEMENTATION_LENGTH} characters or fewer"),
        ));
    }

    Ok(canonical_implementation(trimmed))
}

fn validate_config_contract(value: &str) -> Result<String, ValidationError> {
    let trimmed = value.trim();

    if trimmed.is_empty() {
        return Err(ValidationError::new(
            "configContract",
            "ConfigContract is required",
        ));
    }
    if trimmed.chars().count() > MAX_CONFIG_CONTRACT_LENGTH {
        return Err(ValidationError::new(
            "configContract",
            format!("ConfigContract must be {MAX_CONFIG_CONTRACT_LENGTH} characters or fewer"),
        ));
    }

    Ok(trimmed.to_string())
}

fn validate_priority(value: i32) -> Result<i32, ValidationError> {
    if (1..=50).contains(&value) {
        Ok(value)
    } else {
        Err(
            ValidationError::new("priority", "Priority must be between 1 and 50")
                .with_attempted(value),
        )
    }
}

fn validate_tags(mut tags: Vec<i64>) -> Result<Vec<i64>, ValidationError> {
    if let Some(invalid) = tags.iter().find(|tag| **tag < 0) {
        return Err(
            ValidationError::new("tags", "Tags must be greater than or equal to 0")
                .with_attempted(*invalid),
        );
    }

    tags.sort_unstable();
    tags.dedup();

    Ok(tags)
}

fn parse_fields(value: &Value) -> Result<Vec<IndexerField>, Vec<ValidationError>> {
    let Some(items) = value.as_array() else {
        return Err(vec![ValidationError::new(
            "fields",
            "Fields must be an array of objects",
        )]);
    };

    if items.len() > MAX_FIELDS {
        return Err(vec![ValidationError::new(
            "fields",
            format!("Fields must contain at most {MAX_FIELDS} entries"),
        )]);
    }

    let mut errors = Vec::new();
    let mut seen = HashSet::new();
    let mut fields = Vec::with_capacity(items.len());

    for (index, item) in items.iter().enumerate() {
        let Some(object) = item.as_object() else {
            errors.push(ValidationError::new(
                format!("fields[{index}]"),
                "Field must be an object",
            ));
            continue;
        };

        let name = match object.get("name").and_then(Value::as_str) {
            Some(name) => name.trim(),
            None => {
                errors.push(ValidationError::new(
                    format!("fields[{index}].name"),
                    "Field name is required",
                ));
                continue;
            }
        };

        if name.is_empty() {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                "Field name is required",
            ));
            continue;
        }

        if name.chars().count() > MAX_FIELD_NAME_LENGTH {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                format!("Field name must be {MAX_FIELD_NAME_LENGTH} characters or fewer"),
            ));
            continue;
        }

        if !seen.insert(name.to_ascii_lowercase()) {
            errors.push(ValidationError::new(
                format!("fields[{index}].name"),
                format!("Duplicate field name '{name}'"),
            ));
            continue;
        }

        let order = match object.get("order") {
            None | Some(Value::Null) => index as i64,
            Some(order) => match order.as_i64() {
                Some(order) => order,
                None => {
                    errors.push(ValidationError::new(
                        format!("fields[{index}].order"),
                        "Field order must be an integer",
                    ));
                    continue;
                }
            },
        };

        fields.push(IndexerField {
            order,
            name: name.to_string(),
            value: object.get("value").cloned().unwrap_or(Value::Null),
        });
    }

    if errors.is_empty() {
        Ok(fields)
    } else {
        Err(errors)
    }
}

fn reject_masked_placeholders(fields: &mut [IndexerField]) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    for (index, field) in fields.iter_mut().enumerate() {
        if is_secret_field(&field.name) && field.value.as_str() == Some(MASKED_VALUE) {
            errors.push(ValidationError::new(
                format!("fields[{index}].value"),
                format!("Field '{}' requires a value", field.name),
            ));
        }
    }

    errors
}

fn resolve_masked_fields(
    fields: &mut [IndexerField],
    existing_fields: &[IndexerField],
) -> Vec<ValidationError> {
    let mut errors = Vec::new();

    for (index, field) in fields.iter_mut().enumerate() {
        if !is_secret_field(&field.name) || field.value.as_str() != Some(MASKED_VALUE) {
            continue;
        }

        let existing = existing_fields
            .iter()
            .find(|candidate| candidate.name.eq_ignore_ascii_case(&field.name));

        match existing {
            Some(existing) if has_non_empty_value(&existing.value) => {
                field.value = existing.value.clone();
            }
            _ => errors.push(ValidationError::new(
                format!("fields[{index}].value"),
                format!("Field '{}' requires a value", field.name),
            )),
        }
    }

    errors
}

fn has_non_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(text) => !text.is_empty(),
        _ => true,
    }
}

fn schema_template(name: &str, config_contract: &str) -> Indexer {
    let now = now_rfc3339();

    Indexer {
        id: 0,
        name: name.to_string(),
        implementation: name.to_string(),
        config_contract: config_contract.to_string(),
        enable_rss: true,
        enable_automatic_search: true,
        enable_interactive_search: true,
        priority: DEFAULT_PRIORITY,
        download_client_id: 0,
        tags: Vec::new(),
        fields: vec![
            IndexerField {
                order: 0,
                name: "baseUrl".to_string(),
                value: Value::String(String::new()),
            },
            IndexerField {
                order: 1,
                name: "apiPath".to_string(),
                value: Value::String("/api".to_string()),
            },
            IndexerField {
                order: 2,
                name: "apiKey".to_string(),
                value: Value::String(String::new()),
            },
            IndexerField {
                order: 3,
                name: "categories".to_string(),
                value: Value::Array(Vec::new()),
            },
        ],
        added: now.clone(),
        created_at: now.clone(),
        updated_at: now,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn masks_secret_field_values_only_when_non_empty() {
        assert!(is_secret_field("apiKey"));
        assert!(is_secret_field("myPassword"));
        assert!(is_secret_field("accessToken"));
        assert!(is_secret_field("clientSecret"));
        assert!(!is_secret_field("baseUrl"));

        assert_eq!(
            mask_field_value("apiKey", &json!("secret")),
            json!(MASKED_VALUE)
        );
        assert_eq!(mask_field_value("apiKey", &json!("")), json!(""));
        assert_eq!(
            mask_field_value("baseUrl", &json!("http://x")),
            json!("http://x")
        );
    }

    #[test]
    fn protocol_follows_implementation_then_config_contract() {
        assert_eq!(protocol_for("Torznab", "TorznabSettings"), "torrent");
        assert_eq!(protocol_for("Newznab", "NewznabSettings"), "usenet");
        assert_eq!(protocol_for("Custom", "TorznabSettings"), "torrent");
        assert_eq!(protocol_for("Custom", "NewznabSettings"), "usenet");
    }
}
