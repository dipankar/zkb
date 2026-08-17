//! API request types

use serde::{Deserialize, Serialize};

/// Request to create a note
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateNoteRequest {
    pub title: String,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(default)]
    pub note_type: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Request to update a note
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateNoteRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_type: Option<String>,
    #[serde(default)]
    pub add_tags: Vec<String>,
    #[serde(default)]
    pub remove_tags: Vec<String>,
}

/// Bulk create request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkCreateRequest {
    pub notes: Vec<CreateNoteRequest>,
}

/// Bulk update request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkUpdateRequest {
    pub updates: Vec<BulkUpdateItem>,
}

/// Single item in bulk update
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkUpdateItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(flatten)]
    pub update: UpdateNoteRequest,
}

/// Bulk delete request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkDeleteRequest {
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub slugs: Vec<String>,
}

/// Search request
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SearchRequest {
    pub query: String,
    #[serde(default)]
    pub title_only: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_type: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: usize,
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    20
}

/// Template apply request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplyTemplateRequest {
    pub title: String,
    #[serde(default)]
    pub variables: std::collections::HashMap<String, String>,
}
