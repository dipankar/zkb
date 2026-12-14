//! MCP server implementation for zkb

use std::path::PathBuf;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::ServerInfo,
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use zkb_core::NoteType;
use zkb_notes::crud::{CreateNoteRequest, NoteService, UpdateNoteRequest};
use zkb_notes::promote::PromoteService;
use zkb_search::search::SearchService;
use zkb_storage::{TenantRegistry, Vault, resolve_root};
use zkb_synthesis::health::HealthService;
use zkb_synthesis::synthesis::SynthesisService;

/// MCP server for Zettelkasten Knowledge Base
#[derive(Clone)]
pub struct ZkbMcpServer {
    root: PathBuf,
    tool_router: ToolRouter<Self>,
}

impl ZkbMcpServer {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            tool_router: Self::tool_router(),
        }
    }

    fn open_vault(&self, tenant: &str) -> Result<Vault, String> {
        let registry = TenantRegistry::open(&self.root).map_err(|e| format!("Registry: {e}"))?;
        registry
            .open_vault(tenant)
            .map_err(|e| format!("Tenant '{}': {}", tenant, e))
    }

    fn open_registry(&self) -> Result<TenantRegistry, String> {
        TenantRegistry::open(&self.root).map_err(|e| format!("Registry: {e}"))
    }
}

/// Tools return `Result<String, String>`: rmcp sends `Err` as a tool result
/// with `isError: true`, so agents can tell failures from data.
///
/// Error payload for a failed tool call: `{"error": {"message": "..."}}`.
fn tool_error(e: impl std::fmt::Display) -> String {
    serde_json::json!({ "error": { "message": e.to_string() } }).to_string()
}

// === Parameter types ===

#[derive(Deserialize, JsonSchema)]
pub struct TenantParam {
    /// Tenant name
    pub tenant: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreateTenantParams {
    /// Tenant name (lowercase alphanumeric + hyphens, 2-64 chars)
    pub name: String,
    /// Optional description
    pub description: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct CreateNoteParams {
    /// Tenant name
    pub tenant: String,
    /// Note title
    pub title: String,
    /// Note content (Markdown)
    pub content: String,
    /// Note type: permanent, fleeting, literature, structure
    pub note_type: Option<String>,
    /// Tags to add
    pub tags: Option<Vec<String>>,
    /// Source URL (for literature notes)
    pub source_url: Option<String>,
    /// Source authors (for literature notes)
    pub source_authors: Option<Vec<String>>,
}

#[derive(Deserialize, JsonSchema)]
pub struct NoteRefParams {
    /// Tenant name
    pub tenant: String,
    /// Note slug or ID
    pub note: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct UpdateNoteParams {
    /// Tenant name
    pub tenant: String,
    /// Note slug or ID
    pub note: String,
    /// New title
    pub title: Option<String>,
    /// New content
    pub content: Option<String>,
    /// Tags to add
    pub add_tags: Option<Vec<String>>,
    /// Tags to remove
    pub remove_tags: Option<Vec<String>>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ListNotesParams {
    /// Tenant name
    pub tenant: String,
    /// Filter by note type
    pub note_type: Option<String>,
    /// Filter by tag
    pub tag: Option<String>,
    /// Maximum results (default 50)
    pub limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct SearchParams {
    /// Tenant name
    pub tenant: String,
    /// Search query
    pub query: String,
    /// Maximum results (default 20)
    pub limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct RetrieveParams {
    /// Tenant name
    pub tenant: String,
    /// Search query
    pub query: String,
    /// Maximum notes (default 10)
    pub max_notes: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct SynthesizeGapsParams {
    /// Tenant name
    pub tenant: String,
    /// Minimum shared tags (default 2)
    pub min_tags: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
pub struct WalkParams {
    /// Tenant name
    pub tenant: String,
    /// Starting note slug (random if not specified)
    pub start: Option<String>,
    /// Number of steps (default 10)
    pub steps: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
pub struct PromoteParams {
    /// Tenant name
    pub tenant: String,
    /// Note slug or ID
    pub note: String,
    /// Target type: permanent, literature
    pub to_type: String,
    /// Reason for promotion
    pub context: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GitReconcileParams {
    /// Tenant name
    pub tenant: String,
    /// Strategy: report, import (default), or overwrite
    pub strategy: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GitStatusParams {
    /// Tenant name
    pub tenant: String,
}

// === Tool implementations ===

#[tool_router(router = tool_router)]
impl ZkbMcpServer {
    /// List all knowledge bases (tenants)
    #[tool(description = "List all tenants (knowledge bases) with metadata")]
    pub async fn list_tenants(&self, _params: Parameters<()>) -> Result<String, String> {
        match self
            .open_registry()
            .and_then(|r| r.list_tenants().map_err(|e| e.to_string()))
        {
            Ok(tenants) => serde_json::to_string_pretty(&tenants).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Create a new tenant (knowledge base)
    #[tool(description = "Create a new tenant (knowledge base)")]
    pub async fn create_tenant(
        &self,
        params: Parameters<CreateTenantParams>,
    ) -> Result<String, String> {
        let p = params.0;
        match self.open_registry().and_then(|r| {
            r.create_tenant(&p.name, p.description.as_deref())
                .map_err(|e| e.to_string())
        }) {
            Ok(t) => serde_json::to_string_pretty(&t).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Create a new note
    #[tool(description = "Create a new note in a tenant's knowledge base")]
    pub async fn create_note(
        &self,
        params: Parameters<CreateNoteParams>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let note_type = match p.note_type.as_deref() {
            None => NoteType::default(),
            Some(t) => t.parse().map_err(|_| {
                tool_error(format!(
                    "invalid note_type '{t}': expected permanent, fleeting, literature or structure"
                ))
            })?,
        };
        let service = NoteService::new(&vault);
        match service.create(CreateNoteRequest {
            title: p.title,
            content: p.content,
            note_type,
            tags: p.tags.unwrap_or_default(),
            source_url: p.source_url,
            source_authors: p.source_authors.unwrap_or_default(),
            ..Default::default()
        }) {
            Ok(result) => {
                let warnings: Vec<String> = result.warnings.iter().map(|w| w.message()).collect();
                let n = &result.note;
                serde_json::to_string_pretty(&serde_json::json!({
                    "id": n.meta.id.to_string(),
                    "title": n.meta.title,
                    "slug": n.meta.slug.to_string(),
                    "note_type": n.meta.note_type.as_str(),
                    "tags": n.tags,
                    "warnings": warnings,
                }))
                .map_err(tool_error)
            }
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Get a note with full content
    #[tool(description = "Get a note by slug or ID with full content, tags, and links")]
    pub async fn get_note(&self, params: Parameters<NoteRefParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = NoteService::new(&vault);
        match service.get(&p.note) {
            Ok(Some(n)) => serde_json::to_string_pretty(&serde_json::json!({
                "id": n.meta.id.to_string(),
                "title": n.meta.title,
                "slug": n.meta.slug.to_string(),
                "content": n.content,
                "note_type": n.meta.note_type.as_str(),
                "tags": n.tags,
                "outgoing_links": n.outgoing_links.iter().map(|l| l.target_slug.to_string()).collect::<Vec<_>>(),
                "source_url": n.meta.source_url,
                "source_authors": n.meta.source_authors,
                "folgezettel_id": n.meta.folgezettel_id,
                "created_at": n.meta.created_at.to_rfc3339(),
                "updated_at": n.meta.updated_at.to_rfc3339(),
            }))
            .map_err(tool_error),
            Ok(None) => Err(tool_error(format!("note not found: {}", p.note))),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Update a note
    #[tool(description = "Update an existing note's title, content, or tags")]
    pub async fn update_note(
        &self,
        params: Parameters<UpdateNoteParams>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = NoteService::new(&vault);
        match service.update(
            &p.note,
            UpdateNoteRequest {
                title: p.title,
                content: p.content,
                add_tags: p.add_tags.unwrap_or_default(),
                remove_tags: p.remove_tags.unwrap_or_default(),
                ..Default::default()
            },
        ) {
            Ok(n) => serde_json::to_string_pretty(&serde_json::json!({
                "id": n.meta.id.to_string(),
                "slug": n.meta.slug.to_string(),
                "updated": true,
            }))
            .map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Delete a note
    #[tool(description = "Delete a note by slug or ID")]
    pub async fn delete_note(&self, params: Parameters<NoteRefParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = NoteService::new(&vault);
        match service.delete(&p.note) {
            Ok(deleted) => Ok(serde_json::json!({ "deleted": deleted }).to_string()),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// List notes
    #[tool(description = "List notes with optional filtering by type and tag")]
    pub async fn list_notes(&self, params: Parameters<ListNotesParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = NoteService::new(&vault);
        let filter = zkb_storage::db::NoteFilter {
            note_type: p.note_type,
            tag: p.tag,
            ..Default::default()
        };
        match service.list(filter, Default::default(), p.limit.unwrap_or(50), 0) {
            Ok(result) => serde_json::to_string_pretty(&result).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Search notes
    #[tool(description = "Full-text search across notes in a knowledge base")]
    pub async fn search(&self, params: Parameters<SearchParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SearchService::new(&vault);
        match service.search(&p.query, false, None, p.limit.unwrap_or(20), 0) {
            Ok(resp) => serde_json::to_string_pretty(&serde_json::json!({
                "results": resp.results.iter().map(|r| serde_json::json!({
                    "note_id": r.note_id,
                    "title": r.title,
                    "slug": r.slug,
                    "snippet": r.snippet,
                    "score": r.score,
                    "tags": r.tags,
                })).collect::<Vec<_>>(),
                "total": resp.total,
            }))
            .map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Multi-hop context retrieval
    #[tool(
        description = "Retrieve context by searching notes then expanding via links (multi-hop)"
    )]
    pub async fn retrieve_context(
        &self,
        params: Parameters<RetrieveParams>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SynthesisService::new(&vault);
        match service.retrieve_context(&p.query, p.max_notes.unwrap_or(10)) {
            Ok(result) => serde_json::to_string_pretty(&result).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Health report
    #[tool(
        description = "Knowledge base health report with quality score (0-100), orphans, stale notes"
    )]
    pub async fn health(&self, params: Parameters<TenantParam>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = HealthService::new(&vault);
        match service.check_all() {
            Ok(report) => serde_json::to_string_pretty(&report).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Synthesis agenda
    #[tool(
        description = "Generate a full synthesis agenda: gaps, transitive connections, stale notes, exploration opportunities"
    )]
    pub async fn synthesize_agenda(
        &self,
        params: Parameters<TenantParam>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SynthesisService::new(&vault);
        match service.generate_synthesis_agenda() {
            Ok(agenda) => serde_json::to_string_pretty(&agenda).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Find semantic gaps
    #[tool(
        description = "Find notes sharing tags but not linked (potential connections to create)"
    )]
    pub async fn synthesize_gaps(
        &self,
        params: Parameters<SynthesizeGapsParams>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SynthesisService::new(&vault);
        match service.find_semantic_gaps(p.min_tags.unwrap_or(2)) {
            Ok(gaps) => serde_json::to_string_pretty(&gaps).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Random walk
    #[tool(description = "Random walk through the knowledge graph for serendipitous discovery")]
    pub async fn synthesize_walk(&self, params: Parameters<WalkParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SynthesisService::new(&vault);
        match service.random_walk(p.start.as_deref(), p.steps.unwrap_or(10)) {
            Ok(walk) => serde_json::to_string_pretty(&walk).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Promote a note
    #[tool(
        description = "Promote a note to a higher type (fleeting->permanent, fleeting->literature, literature->permanent)"
    )]
    pub async fn promote(&self, params: Parameters<PromoteParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = PromoteService::new(&vault);
        let to_type: NoteType = match p.to_type.parse() {
            Ok(t) => t,
            Err(_) => {
                return Err(tool_error(format!(
                    "invalid to_type '{}': expected permanent or literature",
                    p.to_type
                )));
            }
        };
        match service.promote(&p.note, to_type, p.context) {
            Ok(result) => {
                let warnings: Vec<String> = result.warnings.iter().map(|w| w.message()).collect();
                serde_json::to_string_pretty(&serde_json::json!({
                    "note_id": result.note_id,
                    "from_type": result.from_type.as_str(),
                    "to_type": result.to_type.as_str(),
                    "warnings": warnings,
                }))
                .map_err(tool_error)
            }
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Backlinks
    #[tool(description = "Show notes that link to a specific note (incoming links)")]
    pub async fn backlinks(&self, params: Parameters<NoteRefParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = NoteService::new(&vault);
        match service.backlinks(&p.note) {
            Ok(links) => serde_json::to_string_pretty(&links).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Compute graph metrics
    #[tool(description = "Compute graph metrics (PageRank, degree centrality) for all notes")]
    pub async fn metrics_compute(&self, params: Parameters<TenantParam>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let service = SynthesisService::new(&vault);
        match service.compute_centrality() {
            Ok(metrics) => serde_json::to_string_pretty(&metrics).map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Reconcile vault after git operations
    #[tool(
        description = "Reconcile the vault after git checkout/merge/pull. Strategies: report, import, overwrite"
    )]
    pub async fn git_reconcile(
        &self,
        params: Parameters<GitReconcileParams>,
    ) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let strategy = match p.strategy.as_deref() {
            Some("report") => zkb_git::GitReconcileStrategy::Report,
            Some("overwrite") => zkb_git::GitReconcileStrategy::Overwrite,
            // Same default as `zkb git reconcile`.
            None | Some("import") => zkb_git::GitReconcileStrategy::Import,
            Some(other) => {
                return Err(tool_error(format!(
                    "unknown strategy '{other}': expected report, import or overwrite"
                )));
            }
        };
        let guard = match zkb_git::GitVaultGuard::new(&vault) {
            Ok(g) => g,
            Err(e) => return Err(tool_error(e)),
        };
        match guard.reconcile(strategy) {
            Ok(report) => serde_json::to_string_pretty(&serde_json::json!({
                "strategy": format!("{:?}", report.strategy).to_lowercase(),
                "imported": report.imported,
                "overwritten": report.overwritten,
                "skipped_conflicts": report.skipped_conflicts,
                "errors": report.errors,
            }))
            .map_err(tool_error),
            Err(e) => Err(tool_error(e)),
        }
    }

    /// Get git status for the vault
    #[tool(
        description = "Show git status for the vault: branch, commit, clean/dirty, drift count, conflict count"
    )]
    pub async fn git_status(&self, params: Parameters<GitStatusParams>) -> Result<String, String> {
        let p = params.0;
        let vault = match self.open_vault(&p.tenant) {
            Ok(v) => v,
            Err(e) => return Err(tool_error(e)),
        };
        let guard = match zkb_git::GitVaultGuard::new_optional(&vault) {
            Ok(g) => g,
            Err(e) => return Err(tool_error(e)),
        };
        let ctx = guard.context();
        let drift = guard.detect_git_drift().unwrap_or_default();
        let conflicts = guard.check_conflicts().unwrap_or_default();
        serde_json::to_string_pretty(&serde_json::json!({
            "is_git_repo": ctx.is_git_repo(),
            "branch": ctx.current_branch(),
            "commit": ctx.head_commit(),
            "clean": ctx.is_clean(),
            "drift_count": drift.len(),
            "conflict_count": conflicts.len(),
        }))
        .map_err(tool_error)
    }
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for ZkbMcpServer {
    fn get_info(&self) -> ServerInfo {
        let mut info = ServerInfo::default();
        info.server_info.name = "zkb".into();
        info.server_info.version = env!("CARGO_PKG_VERSION").into();
        info.instructions = Some(
            "Zettelkasten Knowledge Base. Use list_tenants() to see available knowledge bases, \
             then use tenant name in all other tools. Create notes with create_note(), \
             search with search() or retrieve_context(), check quality with health()."
                .into(),
        );
        info
    }
}

/// Start the MCP server on stdio
pub async fn run_mcp_server(root: Option<PathBuf>) -> Result<(), Box<dyn std::error::Error>> {
    let root = resolve_root(root.as_deref()).map_err(|e| format!("Failed to resolve root: {e}"))?;

    // Ensure registry exists
    let _ = TenantRegistry::open(&root).map_err(|e| format!("Failed to open registry: {e}"))?;

    let server = ZkbMcpServer::new(root);
    let transport = rmcp::transport::io::stdio();
    let service = server.serve(transport).await?;
    service.waiting().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> (ZkbMcpServer, tempfile::TempDir) {
        let dir = tempfile::TempDir::new().unwrap();
        TenantRegistry::open(dir.path())
            .unwrap()
            .create_tenant("kb", None)
            .unwrap();
        (ZkbMcpServer::new(dir.path().to_path_buf()), dir)
    }

    fn create(note_type: Option<&str>) -> Parameters<CreateNoteParams> {
        Parameters(CreateNoteParams {
            tenant: "kb".into(),
            title: "Hello".into(),
            content: "body [[other]]".into(),
            note_type: note_type.map(str::to_string),
            tags: None,
            source_url: None,
            source_authors: None,
        })
    }

    fn note_ref(note: &str) -> Parameters<NoteRefParams> {
        Parameters(NoteRefParams {
            tenant: "kb".into(),
            note: note.into(),
        })
    }

    #[tokio::test]
    async fn failures_are_errors_not_text() {
        let (s, _dir) = server();
        let err = s.get_note(note_ref("missing")).await.unwrap_err();
        let v: serde_json::Value = serde_json::from_str(&err).unwrap();
        assert!(
            v["error"]["message"]
                .as_str()
                .unwrap()
                .contains("not found")
        );

        assert!(
            s.list_notes(Parameters(ListNotesParams {
                tenant: "no-such-tenant".into(),
                note_type: None,
                tag: None,
                limit: None,
            }))
            .await
            .is_err()
        );
    }

    #[tokio::test]
    async fn invalid_note_type_is_rejected_not_defaulted() {
        let (s, _dir) = server();
        assert!(s.create_note(create(Some("permanant"))).await.is_err());
        let ok = s.create_note(create(Some("fleeting"))).await.unwrap();
        let v: serde_json::Value = serde_json::from_str(&ok).unwrap();
        assert_eq!(v["note_type"], "fleeting");
        assert!(s.get_note(note_ref("hello")).await.is_ok());
    }

    #[tokio::test]
    async fn unknown_reconcile_strategy_is_rejected() {
        let (s, _dir) = server();
        let err = s
            .git_reconcile(Parameters(GitReconcileParams {
                tenant: "kb".into(),
                strategy: Some("overwrite-all".into()),
            }))
            .await
            .unwrap_err();
        assert!(err.contains("unknown strategy"), "{err}");
    }
}
