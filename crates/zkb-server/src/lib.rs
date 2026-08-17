//! HTTP REST server for Zettelkasten Knowledge Base
//!
//! Provides REST API endpoints for all KB operations.

pub mod routes;
pub mod server;
pub mod state;

pub use server::run_server;
