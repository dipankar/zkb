//! Note CRUD, attachments, promotion workflow, folgezettel, daily notes,
//! markdown import, user templates, graph helpers, research workflow.
//!
//! Services in this crate take a `&zkb_storage::Vault` and acquire the vault's
//! cross-process write lock around mutations (see `zkb-storage`'s storage
//! contract).

#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod attachment;
pub mod crud;
pub mod daily;
pub mod error;
pub mod folgezettel;
pub mod graph;
pub mod import;
pub mod promote;
pub mod research;
pub mod templates;

pub use attachment::AttachmentService;
pub use crud::NoteService;
pub use error::{NotesError, NotesResult};
pub use promote::PromoteService;
pub use research::ResearchService;
