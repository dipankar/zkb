//! Core domain types and parsers for Zettelkasten Knowledge Base

pub mod error;
pub mod graph;
pub mod link;
pub mod metrics;
pub mod note;
pub mod parser;
pub mod quality;
pub mod research;
pub mod tag;

pub use error::CoreError;
pub use graph::{Direction, GraphEdge, GraphNode, NoteGraph};
pub use link::{LinkType, WikiLink};
pub use note::{ContentHash, Folgezettel, Note, NoteId, NoteMeta, NoteType, Slug};
pub use quality::QualityWarning;
pub use research::{PipelineStats, ResearchMeta, ResearchStatus, SourceMetadata, StatusChange};
pub use tag::Tag;
