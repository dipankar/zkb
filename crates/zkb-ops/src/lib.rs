//! Business operations for Zettelkasten Knowledge Base
//!
//! This crate provides high-level operations shared between CLI and HTTP interfaces.

pub mod attachment;
pub mod crud;
pub mod daily;
pub mod error;
pub mod graph;
pub mod import;
pub mod research;
pub mod search;
pub mod templates;

pub use attachment::AttachmentService;
pub use crud::NoteService;
pub use error::{OpsError, OpsResult};
pub use research::ResearchService;
