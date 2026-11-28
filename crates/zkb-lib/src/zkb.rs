//! Ergonomic wrapper around `zkb_storage::Vault` for the common case.

use std::path::Path;

use zkb_core::metrics::HealthReport;
use zkb_core::{Note, NoteType};
use zkb_notes::crud::{CreateNoteRequest, NoteService, NoteSummary, UpdateNoteRequest};
use zkb_search::search::{SearchResponse, SearchService};
use zkb_storage::{TenantRegistry, Vault};
use zkb_synthesis::health::HealthService;

use crate::Result;

/// One-stop handle to a knowledge base.
///
/// Holds an open [`Vault`] and exposes the most-used operations directly. For
/// anything else, drop down to [`Zkb::vault`] and use the underlying services.
///
/// ```no_run
/// use zkb_lib::Zkb;
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let mut zkb = Zkb::open_tenant(None, "research")?;
/// let note = zkb.create_note("Attention", "Self-attention attends to [[transformer]]")?;
/// let hits = zkb.search("attention", 10)?;
/// # Ok(()) }
/// ```
pub struct Zkb {
    vault: Vault,
}

impl Zkb {
    /// Open a vault by direct path (`<path>/.zkb/zkb.db` must already exist).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        Ok(Self {
            vault: Vault::open(path)?,
        })
    }

    /// Open a vault via the tenant registry. `root = None` uses the default location
    /// (`~/.zkb/`).
    pub fn open_tenant(root: Option<&Path>, tenant: &str) -> Result<Self> {
        let resolved = zkb_storage::resolve_root(root)?;
        let registry = TenantRegistry::open(&resolved)?;
        Ok(Self {
            vault: registry.open_vault(tenant)?,
        })
    }

    /// Initialize a brand-new vault at `path` and open it.
    pub fn init(path: impl AsRef<Path>, config: zkb_storage::VaultConfig) -> Result<Self> {
        Ok(Self {
            vault: Vault::init(path, config)?,
        })
    }

    /// Borrow the underlying vault for advanced operations.
    pub fn vault(&self) -> &Vault {
        &self.vault
    }

    /// Backend-agnostic read view (`zkb_core::Storage`).
    ///
    /// Use this when you want code that's portable across storage backends.
    /// Mutations still go through [`Self::create_note`] / [`Self::update_note`]
    /// — the trait is intentionally read-only.
    pub fn storage(&self) -> zkb_storage::SqliteStorage<'_> {
        self.vault.storage()
    }

    /// Mutable borrow for write-heavy advanced flows.
    pub fn vault_mut(&mut self) -> &mut Vault {
        &mut self.vault
    }

    // -------- Notes --------

    /// Create a permanent note with default settings.
    pub fn create_note(
        &self,
        title: impl Into<String>,
        content: impl Into<String>,
    ) -> Result<Note> {
        let request = CreateNoteRequest {
            title: title.into(),
            content: content.into(),
            note_type: NoteType::Permanent,
            ..Default::default()
        };
        Ok(NoteService::new(&self.vault).create(request)?.note)
    }

    /// Create a note with full control over fields.
    pub fn create_note_with(&self, request: CreateNoteRequest) -> Result<Note> {
        Ok(NoteService::new(&self.vault).create(request)?.note)
    }

    pub fn get_note(&self, identifier: &str) -> Result<Option<Note>> {
        Ok(NoteService::new(&self.vault).get(identifier)?)
    }

    pub fn update_note(&self, identifier: &str, request: UpdateNoteRequest) -> Result<Note> {
        Ok(NoteService::new(&self.vault).update(identifier, request)?)
    }

    pub fn delete_note(&self, identifier: &str) -> Result<bool> {
        Ok(NoteService::new(&self.vault).delete(identifier)?)
    }

    pub fn list_notes(
        &self,
        note_type: Option<NoteType>,
        tag: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<NoteSummary>> {
        let filter = zkb_storage::db::NoteFilter {
            note_type: note_type.map(|nt| nt.to_string()),
            tag: tag.map(String::from),
            ..Default::default()
        };
        let resp = NoteService::new(&self.vault).list(
            filter,
            zkb_storage::db::SortOrder::UpdatedDesc,
            limit,
            offset,
        )?;
        Ok(resp.notes)
    }

    // -------- Search --------

    pub fn search(&self, query: &str, limit: usize) -> Result<SearchResponse> {
        Ok(SearchService::new(&self.vault).search(query, false, None, limit, 0)?)
    }

    // -------- Health --------

    pub fn health(&self) -> Result<HealthReport> {
        Ok(HealthService::new(&self.vault).check_all()?)
    }

    pub fn health_score(&self) -> Result<u32> {
        Ok(HealthService::new(&self.vault).health_score()?)
    }

    // -------- Git (requires `git` feature) --------

    /// Detect git context and return status (branch, commit, drift, conflicts).
    #[cfg(feature = "git")]
    pub fn git_status(&self) -> Result<crate::actions::GitStatusOutput> {
        crate::actions::git_status(&self.vault)
    }

    /// Reconcile the vault after git operations (checkout, merge, pull).
    #[cfg(feature = "git")]
    pub fn git_reconcile(
        &self,
        args: crate::actions::GitReconcileArgs,
    ) -> Result<crate::actions::GitReconcileOutput> {
        crate::actions::git_reconcile(&self.vault, args)
    }

    /// Initialize git integration for this vault (set up .gitignore).
    #[cfg(feature = "git")]
    pub fn git_init(&self) -> Result<crate::actions::GitInitOutput> {
        crate::actions::git_init(&self.vault)
    }
}

impl From<Vault> for Zkb {
    fn from(vault: Vault) -> Self {
        Self { vault }
    }
}

impl From<Zkb> for Vault {
    fn from(z: Zkb) -> Self {
        z.vault
    }
}
