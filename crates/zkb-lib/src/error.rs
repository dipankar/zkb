//! Aggregate error type for `zkb-lib` consumers.
//!
//! Wraps each underlying crate's typed error via `#[from]` so a library consumer
//! can `match` on a single `Error` enum without importing every sub-crate.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("vault required: provide a tenant via Zkb::open or pass a Vault into the action")]
    VaultRequired,

    #[error("note not found: {slug}")]
    NoteNotFound { slug: String },

    #[error("template not found: {name}")]
    TemplateNotFound { name: String },

    #[error(transparent)]
    Core(#[from] zkb_core::CoreError),

    #[error(transparent)]
    Storage(#[from] zkb_storage::StorageError),

    #[error(transparent)]
    Notes(#[from] zkb_notes::NotesError),

    #[error(transparent)]
    Search(#[from] zkb_search::SearchError),

    #[error(transparent)]
    Synthesis(#[from] zkb_synthesis::SynthesisError),

    #[error(transparent)]
    Skills(#[from] zkb_skills::Error),

    #[error(transparent)]
    Templates(#[from] zkb_templates::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Serde(#[from] serde_json::Error),

    #[cfg(feature = "git")]
    #[error(transparent)]
    Git(#[from] zkb_git::GitError),
}
