//! API response types

use serde::{Deserialize, Serialize};

use crate::error::ApiError;

/// Standard API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<ApiError>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ResponseMeta>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: None,
        }
    }

    pub fn success_with_meta(data: T, meta: ResponseMeta) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            meta: Some(meta),
        }
    }

    pub fn error(err: ApiError) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(err),
            meta: None,
        }
    }

    pub fn error_msg(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(ApiError::new(code, message)),
            meta: None,
        }
    }
}

/// Response metadata for pagination
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResponseMeta {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

impl ResponseMeta {
    pub fn paginated(total: u64, limit: usize, offset: usize) -> Self {
        Self {
            total: Some(total),
            limit: Some(limit as u64),
            offset: Some(offset as u64),
            has_more: Some(offset + limit < total as usize),
        }
    }
}

/// Note response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteResponse {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content: String,
    pub note_type: String,
    pub tags: Vec<String>,
    pub outgoing_links: Vec<LinkInfo>,
    pub backlinks: Vec<BacklinkInfo>,
    pub created_at: String,
    pub updated_at: String,
}

/// Link information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkInfo {
    pub target_slug: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display_text: Option<String>,
    pub exists: bool,
}

/// Backlink information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacklinkInfo {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<String>,
}

/// Note list item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteListItem {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub note_type: String,
    pub tags: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// Search hit
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub snippet: String,
    pub score: f64,
    pub tags: Vec<String>,
}

/// Graph data response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphResponse {
    pub nodes: Vec<GraphNode>,
    pub edges: Vec<GraphEdge>,
}

/// Graph node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub id: String,
    pub slug: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note_type: Option<String>,
    pub tags: Vec<String>,
}

/// Graph edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphEdge {
    pub source: String,
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link_text: Option<String>,
}

/// Tag with count
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagInfo {
    pub name: String,
    pub count: u64,
}

/// Bulk operation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkResult {
    pub succeeded: Vec<String>,
    pub failed: Vec<BulkFailure>,
}

/// Bulk operation failure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BulkFailure {
    pub identifier: String,
    pub error: String,
}

/// Vault statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatsResponse {
    pub note_count: u64,
    pub link_count: u64,
    pub tag_count: u64,
    pub template_count: u64,
    pub sequence_count: u64,
    pub storage_bytes: u64,
}

/// Attachment response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentResponse {
    pub id: String,
    pub filename: String,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub note_id: Option<String>,
    pub created_at: String,
}

/// Research pipeline stats
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStatsResponse {
    pub unread: u64,
    pub reading: u64,
    pub processed: u64,
    pub verified: u64,
    pub archived: u64,
    pub total: u64,
}

/// Research metadata response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchMetaResponse {
    pub research_status: String,
    pub archived: bool,
    pub source: SourceMetaResponse,
}

/// Source metadata response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceMetaResponse {
    pub url: Option<String>,
    pub authors: Vec<String>,
    pub date: Option<String>,
    pub confidence: Option<u8>,
    pub reliability: Option<u8>,
    pub doi: Option<String>,
    pub publisher: Option<String>,
}

/// Citation info response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitationResponse {
    pub target_slug: String,
    pub target_title: Option<String>,
    pub link_text: Option<String>,
    pub context: Option<String>,
    pub line_number: Option<u32>,
    pub resolved: bool,
}

/// Citing note response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitingNoteResponse {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    pub context: Option<String>,
    pub line_number: Option<u32>,
}
