//! Core domain types and parsers for Zettelkasten Knowledge Base.
//!
//! Library crate — public functions return `Result<T, CoreError>`. Lints below
//! flag any new `.unwrap()` / `.expect()` / `panic!` introduced into library
//! paths so they can be replaced with proper error propagation.

#![cfg_attr(
    not(test),
    warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod error;
pub mod graph;
pub mod link;
pub mod metrics;
pub mod note;
pub mod parser;
pub mod quality;
pub mod research;
pub mod storage;
pub mod tag;

pub use error::CoreError;
pub use graph::{Direction, GraphEdge, GraphNode, NoteGraph};
pub use link::{LinkType, WikiLink};
pub use note::{ContentHash, Folgezettel, Note, NoteId, NoteMeta, NoteType, Slug};
pub use quality::QualityWarning;
pub use research::{PipelineStats, ResearchMeta, ResearchStatus, SourceMetadata, StatusChange};
pub use storage::{
    LinkGraph, NoteQuery, NoteRepository, NoteSummary, SearchHit, SearchIndex, Storage,
};
pub use tag::Tag;
