//! API routes

use std::sync::Arc;

use axum::{
    Router,
    body::Bytes,
    extract::{Path, Query, State},
    http::StatusCode,
    response::Json,
    routing::{delete, get, post, put},
};
use serde::Deserialize;

use zkb_api::{ApiResponse, response::*};
use zkb_core::research::{ResearchStatus, SourceMetadata};
use zkb_notes::{crud::NoteService, AttachmentService, ResearchService};
use zkb_search::search::SearchService;

use crate::state::AppState;

/// Maximum page size for list endpoints.
const MAX_LIMIT: usize = 1000;

type AppRouter = Router<Arc<AppState>>;

/// Log an error and return a generic 500 status code.
fn log_err<E: std::fmt::Display>(err: E) -> StatusCode {
    tracing::error!(error = %err, "request failed");
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Build all API routes
pub fn api_routes() -> AppRouter {
    Router::new()
        // Health check
        .route("/api/health", get(health))
        // Notes
        .route("/api/notes", get(list_notes).post(create_note))
        .route("/api/notes/{id}", get(get_note).delete(delete_note))
        // Search
        .route("/api/search", get(search))
        // Stats
        .route("/api/stats", get(stats))
        // Attachments
        .route("/api/attachments", get(list_attachments).post(upload_attachment))
        .route("/api/attachments/{id}", get(get_attachment).delete(delete_attachment))
        .route("/api/attachments/{id}/download", get(download_attachment))
        .route("/api/attachments/{id}/link", put(link_attachment))
        .route("/api/notes/{id}/attachments", get(note_attachments))
        // Research
        .route("/api/notes/{id}/research-status", put(set_research_status))
        .route("/api/notes/{id}/citations", get(get_citations))
        .route("/api/notes/{id}/citing", get(get_citing_notes))
        .route("/api/notes/{id}/source-meta", put(set_source_metadata))
        .route("/api/research/pipeline", get(research_pipeline))
        .route("/api/research/notes", get(research_notes))
}

/// Health check endpoint
async fn health() -> Json<ApiResponse<serde_json::Value>> {
    Json(ApiResponse::success(serde_json::json!({
        "status": "ok"
    })))
}

/// List query parameters
#[derive(Debug, Deserialize, Default)]
struct ListQuery {
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    offset: usize,
    note_type: Option<String>,
    tag: Option<String>,
    #[serde(default = "default_sort")]
    sort: String,
}

fn default_limit() -> usize {
    20
}

/// Clamp a limit to the allowed range.
fn clamp_limit(limit: usize) -> usize {
    limit.min(MAX_LIMIT)
}

fn default_sort() -> String {
    "updated".to_string()
}

/// List notes
async fn list_notes(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListQuery>,
) -> Result<Json<ApiResponse<Vec<NoteListItem>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = NoteService::new(&vault);

    let filter = zkb_storage::db::NoteFilter {
        note_type: query.note_type,
        tag: query.tag,
        ..Default::default()
    };

    let sort = match query.sort.as_str() {
        "created" => zkb_storage::db::SortOrder::CreatedDesc,
        "title" => zkb_storage::db::SortOrder::TitleAsc,
        _ => zkb_storage::db::SortOrder::UpdatedDesc,
    };

    let limit = clamp_limit(query.limit);

    let result = service
        .list(filter, sort, limit, query.offset)
        .map_err(log_err)?;

    let items: Vec<NoteListItem> = result
        .notes
        .into_iter()
        .map(|n| NoteListItem {
            id: n.id,
            title: n.title,
            slug: n.slug,
            note_type: n.note_type,
            tags: n.tags,
            created_at: n.created_at,
            updated_at: n.updated_at,
        })
        .collect();

    let meta = ResponseMeta::paginated(result.total, query.limit, query.offset);
    Ok(Json(ApiResponse::success_with_meta(items, meta)))
}

/// Create note request body
#[derive(Debug, Deserialize)]
struct CreateNoteBody {
    title: String,
    content: String,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default = "default_note_type")]
    note_type: String,
}

fn default_note_type() -> String {
    "permanent".to_string()
}

/// Create a note
async fn create_note(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateNoteBody>,
) -> Result<Json<ApiResponse<NoteListItem>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = NoteService::new(&vault);

    let note = service
        .create(zkb_notes::crud::CreateNoteRequest {
            title: body.title,
            content: body.content,
            tags: body.tags,
            note_type: body.note_type.parse().unwrap_or_default(),
            ..Default::default()
        })
        .map_err(log_err)?;

    let created = note.note;
    Ok(Json(ApiResponse::success(NoteListItem {
        id: created.meta.id.to_string(),
        title: created.meta.title,
        slug: created.meta.slug.to_string(),
        note_type: created.meta.note_type.to_string(),
        tags: created.tags,
        created_at: created.meta.created_at.to_rfc3339(),
        updated_at: created.meta.updated_at.to_rfc3339(),
    })))
}

/// Get a note by ID or slug
async fn get_note(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<NoteResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = NoteService::new(&vault);

    let note = service
        .get(&id)
        .map_err(log_err)?
        .ok_or(StatusCode::NOT_FOUND)?;

    let backlinks = service
        .backlinks(&id)
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(NoteResponse {
        id: note.meta.id.to_string(),
        title: note.meta.title,
        slug: note.meta.slug.to_string(),
        content: note.content,
        note_type: note.meta.note_type.to_string(),
        tags: note.tags,
        outgoing_links: note
            .outgoing_links
            .into_iter()
            .map(|l| LinkInfo {
                target_slug: l.target_slug.to_string(),
                target_title: None,
                display_text: l.display_text,
                exists: true,
            })
            .collect(),
        backlinks: backlinks
            .into_iter()
            .map(|b| BacklinkInfo {
                source_id: b.source_id,
                source_slug: b.source_slug,
                source_title: b.source_title,
                context: b.context,
            })
            .collect(),
        created_at: note.meta.created_at.to_rfc3339(),
        updated_at: note.meta.updated_at.to_rfc3339(),
    })))
}

/// Delete a note
async fn delete_note(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<bool>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = NoteService::new(&vault);

    let deleted = service
        .delete(&id)
        .map_err(log_err)?;

    if deleted {
        Ok(Json(ApiResponse::success(true)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// Search query parameters
#[derive(Debug, Deserialize)]
struct SearchQuery {
    q: String,
    #[serde(default)]
    title_only: bool,
    tag: Option<String>,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    offset: usize,
}

/// Search notes
async fn search(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> Result<Json<ApiResponse<Vec<SearchHit>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = SearchService::new(&vault);

    let limit = clamp_limit(query.limit);

    let result = service
        .search(
            &query.q,
            query.title_only,
            query.tag.as_deref(),
            limit,
            query.offset,
        )
        .map_err(log_err)?;

    let hits: Vec<SearchHit> = result
        .results
        .into_iter()
        .map(|r| SearchHit {
            id: r.note_id,
            title: r.title,
            slug: r.slug,
            snippet: r.snippet,
            score: r.score,
            tags: r.tags,
        })
        .collect();

    let meta = ResponseMeta::paginated(result.total, limit, query.offset);
    Ok(Json(ApiResponse::success_with_meta(hits, meta)))
}

/// Get vault statistics
async fn stats(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<StatsResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let vault_stats = vault
        .stats()
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(StatsResponse {
        note_count: vault_stats.note_count,
        link_count: vault_stats.link_count,
        tag_count: vault_stats.tag_count,
        template_count: vault_stats.template_count,
        sequence_count: vault_stats.sequence_count,
        storage_bytes: vault_stats.storage_bytes,
    })))
}

// ========== Attachment Routes ==========

/// List attachments query
#[derive(Debug, Deserialize, Default)]
struct AttachmentListQuery {
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    offset: usize,
}

/// List all attachments
async fn list_attachments(
    State(state): State<Arc<AppState>>,
    Query(query): Query<AttachmentListQuery>,
) -> Result<Json<ApiResponse<Vec<AttachmentResponse>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let limit = clamp_limit(query.limit);

    let attachments = service
        .list(limit, query.offset)
        .map_err(log_err)?;

    let items: Vec<AttachmentResponse> = attachments
        .into_iter()
        .map(|a| AttachmentResponse {
            id: a.id,
            filename: a.filename,
            mime_type: a.mime_type,
            size_bytes: a.size_bytes,
            note_id: a.note_id,
            created_at: a.created_at,
        })
        .collect();

    Ok(Json(ApiResponse::success(items)))
}

/// Upload attachment request
#[derive(Debug, Deserialize)]
struct UploadQuery {
    filename: String,
    note_id: Option<String>,
    mime_type: Option<String>,
}

/// Reject filenames that contain path traversal or separators.
fn sanitize_filename(name: &str) -> Option<&str> {
    if name.is_empty()
        || name.contains("..")
        || name.contains('/')
        || name.contains('\\')
        || name.starts_with('.')
    {
        None
    } else {
        Some(name)
    }
}

/// Upload an attachment
async fn upload_attachment(
    State(state): State<Arc<AppState>>,
    Query(query): Query<UploadQuery>,
    body: Bytes,
) -> Result<Json<ApiResponse<AttachmentResponse>>, StatusCode> {
    let filename = sanitize_filename(&query.filename).ok_or_else(|| {
        tracing::warn!(filename = %query.filename, "rejected unsafe attachment filename");
        StatusCode::BAD_REQUEST
    })?;

    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let attachment = service
        .upload(
            filename,
            &body,
            query.note_id.as_deref(),
            query.mime_type.as_deref(),
        )
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(AttachmentResponse {
        id: attachment.id,
        filename: attachment.filename,
        mime_type: attachment.mime_type,
        size_bytes: attachment.size_bytes,
        note_id: attachment.note_id,
        created_at: attachment.created_at,
    })))
}

/// Get attachment metadata
async fn get_attachment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<AttachmentResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let attachment = service
        .get(&id)
        .map_err(log_err)?
        .ok_or(StatusCode::NOT_FOUND)?;

    Ok(Json(ApiResponse::success(AttachmentResponse {
        id: attachment.id,
        filename: attachment.filename,
        mime_type: attachment.mime_type,
        size_bytes: attachment.size_bytes,
        note_id: attachment.note_id,
        created_at: attachment.created_at,
    })))
}

/// Download attachment content
async fn download_attachment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<(StatusCode, Bytes), StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let (_attachment, data) = service
        .download(&id)
        .map_err(|e| {
            tracing::warn!(error = %e, attachment_id = %id, "attachment download failed");
            StatusCode::NOT_FOUND
        })?;

    Ok((StatusCode::OK, Bytes::from(data)))
}

/// Delete an attachment
async fn delete_attachment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<bool>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let deleted = service
        .delete(&id)
        .map_err(log_err)?;

    if deleted {
        Ok(Json(ApiResponse::success(true)))
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}

/// Link attachment request
#[derive(Debug, Deserialize)]
struct LinkAttachmentBody {
    note_id: String,
}

/// Link attachment to note
async fn link_attachment(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<LinkAttachmentBody>,
) -> Result<Json<ApiResponse<bool>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    service
        .link_to_note(&id, &body.note_id)
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(true)))
}

/// Get attachments for a note
async fn note_attachments(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Vec<AttachmentResponse>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = AttachmentService::new(&vault);

    let attachments = service
        .list_for_note(&id)
        .map_err(log_err)?;

    let items: Vec<AttachmentResponse> = attachments
        .into_iter()
        .map(|a| AttachmentResponse {
            id: a.id,
            filename: a.filename,
            mime_type: a.mime_type,
            size_bytes: a.size_bytes,
            note_id: a.note_id,
            created_at: a.created_at,
        })
        .collect();

    Ok(Json(ApiResponse::success(items)))
}

// ========== Research Routes ==========

/// Set research status request
#[derive(Debug, Deserialize)]
struct SetStatusBody {
    status: String,
}

/// Set research status for a note
async fn set_research_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<SetStatusBody>,
) -> Result<Json<ApiResponse<ResearchMetaResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let status: ResearchStatus = body
        .status
        .parse()
        .map_err(|_| StatusCode::BAD_REQUEST)?;

    let meta = service
        .set_status(&id, status)
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(ResearchMetaResponse {
        research_status: meta.research_status.to_string(),
        archived: meta.archived,
        source: SourceMetaResponse {
            url: meta.source.url,
            authors: meta.source.authors,
            date: meta.source.date,
            confidence: meta.source.confidence,
            reliability: meta.source.reliability,
            doi: meta.source.doi,
            publisher: meta.source.publisher,
        },
    })))
}

/// Get citations (outgoing) from a note
async fn get_citations(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Vec<CitationResponse>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let citations = service
        .get_citations(&id)
        .map_err(log_err)?;

    let items: Vec<CitationResponse> = citations
        .into_iter()
        .map(|c| CitationResponse {
            target_slug: c.target_slug,
            target_title: c.target_title,
            link_text: c.link_text,
            context: c.context,
            line_number: c.line_number,
            resolved: c.resolved,
        })
        .collect();

    Ok(Json(ApiResponse::success(items)))
}

/// Get notes that cite this note
async fn get_citing_notes(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> Result<Json<ApiResponse<Vec<CitingNoteResponse>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let citing = service
        .get_citing_notes(&id)
        .map_err(log_err)?;

    let items: Vec<CitingNoteResponse> = citing
        .into_iter()
        .map(|c| CitingNoteResponse {
            source_id: c.source_id,
            source_slug: c.source_slug,
            source_title: c.source_title,
            context: c.context,
            line_number: c.line_number,
        })
        .collect();

    Ok(Json(ApiResponse::success(items)))
}

/// Set source metadata request
#[derive(Debug, Deserialize)]
struct SetSourceMetaBody {
    url: Option<String>,
    authors: Option<Vec<String>>,
    date: Option<String>,
    confidence: Option<u8>,
    reliability: Option<u8>,
    doi: Option<String>,
    publisher: Option<String>,
}

/// Set source metadata for a note
async fn set_source_metadata(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<SetSourceMetaBody>,
) -> Result<Json<ApiResponse<SourceMetaResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let source = SourceMetadata {
        url: body.url,
        authors: body.authors.unwrap_or_default(),
        date: body.date,
        confidence: body.confidence.map(|c| c.clamp(1, 5)),
        reliability: body.reliability.map(|r| r.clamp(1, 5)),
        doi: body.doi,
        publisher: body.publisher,
    };

    let meta = service
        .set_source_metadata(&id, source)
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(SourceMetaResponse {
        url: meta.source.url,
        authors: meta.source.authors,
        date: meta.source.date,
        confidence: meta.source.confidence,
        reliability: meta.source.reliability,
        doi: meta.source.doi,
        publisher: meta.source.publisher,
    })))
}

/// Get research pipeline stats
async fn research_pipeline(
    State(state): State<Arc<AppState>>,
) -> Result<Json<ApiResponse<PipelineStatsResponse>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let stats = service
        .pipeline_stats()
        .map_err(log_err)?;

    Ok(Json(ApiResponse::success(PipelineStatsResponse {
        unread: stats.unread,
        reading: stats.reading,
        processed: stats.processed,
        verified: stats.verified,
        archived: stats.archived,
        total: stats.total,
    })))
}

/// Research notes query
#[derive(Debug, Deserialize, Default)]
struct ResearchNotesQuery {
    status: Option<String>,
    archived: Option<bool>,
}

/// List research notes by status
async fn research_notes(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ResearchNotesQuery>,
) -> Result<Json<ApiResponse<Vec<NoteListItem>>>, StatusCode> {
    let vault = state.vault.lock().map_err(|e: std::sync::PoisonError<_>| {
        tracing::error!(error = ?e, "vault mutex poisoned");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    let service = ResearchService::new(&vault);

    let notes = if query.archived.unwrap_or(false) {
        service
            .list_archived()
            .map_err(log_err)?
    } else if let Some(status_str) = query.status {
        let status: ResearchStatus = status_str
            .parse()
            .map_err(|_| StatusCode::BAD_REQUEST)?;
        service
            .list_by_status(status)
            .map_err(log_err)?
    } else {
        service
            .list_by_status(ResearchStatus::Unread)
            .map_err(log_err)?
    };

    let items: Vec<NoteListItem> = notes
        .into_iter()
        .map(|n| NoteListItem {
            id: n.id,
            title: n.title,
            slug: n.slug,
            note_type: n.note_type,
            tags: n.tags,
            created_at: n.created_at,
            updated_at: n.updated_at,
        })
        .collect();

    Ok(Json(ApiResponse::success(items)))
}
