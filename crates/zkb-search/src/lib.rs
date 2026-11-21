//! Full-text search and multi-hop retrieval for a zkb vault.

#![warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod error;
pub mod search;

pub use error::{SearchError, SearchOpResult};
pub use search::{SearchResponse, SearchResult, SearchService};
