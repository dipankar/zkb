//! MCP server for Zettelkasten Knowledge Base
//!
//! Exposes zkb operations as MCP tools for AI agent integration.
//! Uses stdio transport for Claude Desktop/IDE integration.

pub mod server;

pub use server::{ZkbMcpServer, run_mcp_server};
