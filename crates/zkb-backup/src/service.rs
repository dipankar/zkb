//! Backup and restore service
//!
//! Uses rusqlite's online backup API + zstd compression + S3-compatible object storage.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use object_store::aws::AmazonS3Builder;
use object_store::{ObjectStore, PutPayload};
use serde::{Deserialize, Serialize};
use zkb_storage::Vault;

use crate::error::{BackupError, BackupResult};

/// Result of a backup operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupResult_ {
    pub path: String,
    pub size_bytes: u64,
    pub timestamp: String,
    pub note_count: u64,
    pub checksum: String,
}

/// A backup entry in the listing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupEntry {
    pub path: String,
    pub size_bytes: u64,
    pub last_modified: String,
}

/// S3 connection configuration
#[derive(Debug, Clone)]
pub struct S3Config {
    pub bucket: String,
    pub endpoint: Option<String>,
    pub region: Option<String>,
    pub prefix: Option<String>,
}

/// Service for backup/restore operations
pub struct BackupService {
    store: Arc<dyn ObjectStore>,
    prefix: String,
}

impl BackupService {
    /// Create a new backup service with S3 configuration
    pub fn new(config: &S3Config) -> BackupResult<Self> {
        let mut builder = AmazonS3Builder::from_env().with_bucket_name(&config.bucket);

        if let Some(ref endpoint) = config.endpoint {
            builder = builder.with_endpoint(endpoint).with_allow_http(true);
        }

        if let Some(ref region) = config.region {
            builder = builder.with_region(region);
        }

        let store = builder.build()?;
        let prefix = config.prefix.clone().unwrap_or_default();

        Ok(Self {
            store: Arc::new(store),
            prefix,
        })
    }

    /// Create a backup of a vault's SQLite database
    pub async fn backup(&self, vault: &Vault, tenant_name: &str) -> BackupResult<BackupResult_> {
        let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();

        // Get stats before backup
        let stats = vault.stats()?;

        // Step 1: Create SQLite online backup to temp file
        let temp_dir = tempfile::tempdir()?;
        let backup_db_path = temp_dir.path().join("backup.db");

        {
            let src_conn = vault.db().conn();
            let mut dst_conn = rusqlite::Connection::open(&backup_db_path)?;
            let backup = rusqlite::backup::Backup::new(src_conn, &mut dst_conn)?;
            backup.run_to_completion(100, std::time::Duration::from_millis(10), None)?;
        }

        // Step 2: Compress with zstd
        let compressed_path = temp_dir.path().join("backup.db.zst");
        {
            let input = std::fs::File::open(&backup_db_path)?;
            let output = std::fs::File::create(&compressed_path)?;
            let mut encoder = zstd::Encoder::new(output, 3)?;
            std::io::copy(&mut std::io::BufReader::new(input), &mut encoder)?;
            encoder.finish()?;
        }

        // Compute checksum
        let compressed_data = std::fs::read(&compressed_path)?;
        let checksum = blake3::hash(&compressed_data).to_hex().to_string();
        let size_bytes = compressed_data.len() as u64;

        // Step 3: Upload to S3
        let key = if self.prefix.is_empty() {
            format!("{}/zkb-{}.db.zst", tenant_name, timestamp)
        } else {
            format!("{}/{}/zkb-{}.db.zst", self.prefix, tenant_name, timestamp)
        };

        let location = object_store::path::Path::from(key.clone());
        self.store
            .put(&location, PutPayload::from(compressed_data))
            .await?;

        // Step 4: Upload manifest
        let manifest = serde_json::json!({
            "tenant": tenant_name,
            "timestamp": Utc::now().to_rfc3339(),
            "db_size_bytes": size_bytes,
            "note_count": stats.note_count,
            "link_count": stats.link_count,
            "checksum_blake3": checksum,
        });

        let manifest_key = key.replace(".db.zst", ".manifest.json");
        let manifest_location = object_store::path::Path::from(manifest_key);
        self.store
            .put(
                &manifest_location,
                PutPayload::from(serde_json::to_vec_pretty(&manifest)?),
            )
            .await?;

        Ok(BackupResult_ {
            path: key,
            size_bytes,
            timestamp: Utc::now().to_rfc3339(),
            note_count: stats.note_count,
            checksum,
        })
    }

    /// Restore a vault from S3
    ///
    /// The vault must NOT be open during restore. Pass the db file path directly.
    pub async fn restore(&self, db_path: &Path, s3_key: &str) -> BackupResult<()> {
        let location = object_store::path::Path::from(s3_key);

        // Download compressed backup
        let result = self.store.get(&location).await?;
        let compressed_data = result.bytes().await?;

        // Decompress to temp file in same directory (for atomic rename)
        let parent = db_path
            .parent()
            .ok_or_else(|| BackupError::Restore("Invalid db path".to_string()))?;
        let temp_path = parent.join("zkb.db.restore.tmp");

        {
            let input = std::io::Cursor::new(&compressed_data);
            let output = std::fs::File::create(&temp_path)?;
            let mut decoder = zstd::Decoder::new(input)?;
            std::io::copy(&mut decoder, &mut std::io::BufWriter::new(output))?;
        }

        // Atomic rename
        std::fs::rename(&temp_path, db_path)?;

        Ok(())
    }

    /// List available backups for a tenant
    pub async fn list_backups(&self, tenant_name: &str) -> BackupResult<Vec<BackupEntry>> {
        let prefix = if self.prefix.is_empty() {
            format!("{}/", tenant_name)
        } else {
            format!("{}/{}/", self.prefix, tenant_name)
        };

        let prefix_path = object_store::path::Path::from(prefix);
        let result = self.store.list(Some(&prefix_path));

        use futures::TryStreamExt;
        let objects: Vec<_> = result.try_collect().await?;

        let mut entries = Vec::new();
        for obj in objects {
            let path = obj.location.to_string();
            // Only include .db.zst files, not manifests
            if path.ends_with(".db.zst") {
                entries.push(BackupEntry {
                    path,
                    size_bytes: obj.size as u64,
                    last_modified: obj.last_modified.to_rfc3339(),
                });
            }
        }

        // Sort by path (which includes timestamp) descending
        entries.sort_by(|a, b| b.path.cmp(&a.path));

        Ok(entries)
    }
}

/// Parse an S3 URL like "s3://bucket/path/to/file.db.zst" into (bucket, key)
pub fn parse_s3_url(url: &str) -> Option<(String, String)> {
    let url = url.strip_prefix("s3://")?;
    let (bucket, key) = url.split_once('/')?;
    Some((bucket.to_string(), key.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_s3_url() {
        let (bucket, key) = parse_s3_url("s3://my-bucket/research/zkb-20260406.db.zst").unwrap();
        assert_eq!(bucket, "my-bucket");
        assert_eq!(key, "research/zkb-20260406.db.zst");
    }

    #[test]
    fn test_parse_s3_url_invalid() {
        assert!(parse_s3_url("https://example.com").is_none());
        assert!(parse_s3_url("s3://bucket-only").is_none());
    }

    #[test]
    fn test_local_backup_restore() {
        // Test the SQLite backup + zstd compression cycle without S3
        let dir = tempfile::TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), zkb_storage::VaultConfig::default()).unwrap();

        // Create a note to have some data
        vault.db().conn().execute(
            "INSERT INTO notes (id, title, slug, content, content_hash, created_at, updated_at, note_type)
             VALUES ('test-1', 'Test', 'test', 'Content', 'hash', '2024-01-01', '2024-01-01', 'permanent')",
            [],
        ).unwrap();

        // Backup
        let backup_path = dir.path().join("backup.db");
        {
            let src_conn = vault.db().conn();
            let mut dst_conn = rusqlite::Connection::open(&backup_path).unwrap();
            let backup = rusqlite::backup::Backup::new(src_conn, &mut dst_conn).unwrap();
            backup
                .run_to_completion(100, std::time::Duration::from_millis(1), None)
                .unwrap();
        }

        // Compress
        let compressed_path = dir.path().join("backup.db.zst");
        {
            let input = std::fs::File::open(&backup_path).unwrap();
            let output = std::fs::File::create(&compressed_path).unwrap();
            let mut encoder = zstd::Encoder::new(output, 3).unwrap();
            std::io::copy(&mut std::io::BufReader::new(input), &mut encoder).unwrap();
            encoder.finish().unwrap();
        }

        // Decompress
        let restored_path = dir.path().join("restored.db");
        {
            let input = std::fs::File::open(&compressed_path).unwrap();
            let output = std::fs::File::create(&restored_path).unwrap();
            let mut decoder = zstd::Decoder::new(std::io::BufReader::new(input)).unwrap();
            std::io::copy(&mut decoder, &mut std::io::BufWriter::new(output)).unwrap();
        }

        // Verify restored DB
        let conn = rusqlite::Connection::open(&restored_path).unwrap();
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))
            .unwrap();
        assert_eq!(count, 1);

        let title: String = conn
            .query_row("SELECT title FROM notes WHERE id = 'test-1'", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(title, "Test");
    }
}
