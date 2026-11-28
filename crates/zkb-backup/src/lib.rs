//! Backup and restore for Zettelkasten Knowledge Base.
//!
//! S3-compatible object storage with zstd compression.

#![warn(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod error;
pub mod service;

pub use error::{BackupError, BackupResult};
pub use service::{
    BackupEntry, BackupResult_ as BackupResultInfo, BackupService, S3Config, parse_s3_url,
};
