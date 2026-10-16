//! Business operations for Zettelkasten Knowledge Base
//!
//! This crate provides high-level operations shared between CLI and HTTP interfaces.

pub mod attachment;
pub mod crud;
pub mod daily;
pub mod error;
pub mod folgezettel;
pub mod graph;
pub mod health;
pub mod import;
pub mod promote;
pub mod research;
pub mod search;
pub mod synthesis;
pub mod templates;

pub use attachment::AttachmentService;
pub use crud::NoteService;
pub use error::{OpsError, OpsResult};
pub use health::HealthService;
pub use promote::PromoteService;
pub use research::ResearchService;
pub use synthesis::SynthesisService;
