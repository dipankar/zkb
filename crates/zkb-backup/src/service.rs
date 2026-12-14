//! Backup and restore service
//!
//! Uses rusqlite's online backup API + zstd compression + S3-compatible object storage.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Utc;
use object_store::aws::AmazonS3Builder;
use object_store::{ObjectStore, ObjectStoreExt, PutPayload};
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

        let store = builder
            .build()
            .map_err(|e| BackupError::Config(e.to_string()))?;
        let prefix = config.prefix.clone().unwrap_or_default();

        Ok(Self {
            store: Arc::new(store),
            prefix,
        })
    }

    /// Build a service over any [`ObjectStore`] (e.g. an in-memory store in
    /// tests, or a store configured with custom retry/timeout options).
    pub fn from_store(store: Arc<dyn ObjectStore>, prefix: impl Into<String>) -> Self {
        Self {
            store,
            prefix: prefix.into(),
        }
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

        let manifest_key = manifest_key_for(&key).unwrap_or_else(|| format!("{key}.manifest.json"));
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
    /// The vault must NOT be open for writing during restore (hold its write
    /// lock). Pass the db file path directly.
    ///
    /// The download is verified before anything is replaced: if the backup's
    /// `.manifest.json` is present its BLAKE3 checksum must match, and the
    /// decompressed file must pass SQLite's `quick_check`. Any stale rollback
    /// journal / WAL next to the old database is removed so SQLite cannot
    /// replay it into the restored file.
    pub async fn restore(&self, db_path: &Path, s3_key: &str) -> BackupResult<()> {
        let location = object_store::path::Path::from(s3_key);

        // Download compressed backup
        let result = self.store.get(&location).await?;
        let compressed_data = result.bytes().await?;

        if let Some(expected) = self.manifest_checksum(s3_key).await? {
            let actual = blake3::hash(&compressed_data).to_hex().to_string();
            if actual != expected {
                return Err(BackupError::Integrity(format!(
                    "checksum mismatch for {s3_key}: manifest {expected}, downloaded {actual}"
                )));
            }
        }

        // Decompress to temp file in same directory (for atomic rename)
        let parent = db_path
            .parent()
            .ok_or_else(|| BackupError::Restore("Invalid db path".to_string()))?;
        let temp_path = parent.join("zkb.db.restore.tmp");

        let verified = (|| -> BackupResult<()> {
            {
                let input = std::io::Cursor::new(&compressed_data);
                let output = std::fs::File::create(&temp_path)?;
                let mut decoder = zstd::Decoder::new(input)?;
                let mut writer = std::io::BufWriter::new(output);
                std::io::copy(&mut decoder, &mut writer)?;
                let output = writer
                    .into_inner()
                    .map_err(|e| BackupError::Io(e.into_error()))?;
                output.sync_all()?;
            }
            verify_sqlite(&temp_path)
        })();
        if let Err(e) = verified {
            let _ = std::fs::remove_file(&temp_path);
            return Err(e);
        }

        for suffix in ["-journal", "-wal", "-shm"] {
            let mut side = db_path.as_os_str().to_owned();
            side.push(suffix);
            match std::fs::remove_file(PathBuf::from(side)) {
                Ok(()) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(e.into()),
            }
        }

        // Atomic rename
        std::fs::rename(&temp_path, db_path)?;

        Ok(())
    }

    /// Checksum recorded in the backup's manifest, if the manifest exists.
    async fn manifest_checksum(&self, s3_key: &str) -> BackupResult<Option<String>> {
        let Some(manifest_key) = manifest_key_for(s3_key) else {
            return Ok(None);
        };
        let location = object_store::path::Path::from(manifest_key);
        let bytes = match self.store.get(&location).await {
            Ok(r) => r.bytes().await?,
            Err(object_store::Error::NotFound { .. }) => return Ok(None),
            Err(e) => return Err(e.into()),
        };
        let manifest: serde_json::Value = serde_json::from_slice(&bytes)?;
        Ok(manifest
            .get("checksum_blake3")
            .and_then(|v| v.as_str())
            .map(str::to_string))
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
                    size_bytes: obj.size,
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

/// `<prefix>/zkb-<ts>.db.zst` -> `<prefix>/zkb-<ts>.manifest.json`.
fn manifest_key_for(key: &str) -> Option<String> {
    key.strip_suffix(".db.zst")
        .map(|stem| format!("{stem}.manifest.json"))
}

/// Open `path` read-only and run SQLite's `quick_check`.
fn verify_sqlite(path: &Path) -> BackupResult<()> {
    let conn =
        rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let result: String = conn
        .query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|e| BackupError::Integrity(format!("not a valid SQLite database: {e}")))?;
    if result != "ok" {
        return Err(BackupError::Integrity(format!(
            "SQLite quick_check failed: {result}"
        )));
    }
    Ok(())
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

    fn vault_with_note(dir: &Path) -> Vault {
        let vault = Vault::init(dir, zkb_storage::VaultConfig::default()).unwrap();
        vault.db().conn().execute(
            "INSERT INTO notes (id, title, slug, content, content_hash, created_at, updated_at, note_type)
             VALUES ('n1', 'Kept', 'kept', 'Body', 'h', '2024-01-01', '2024-01-01', 'permanent')",
            [],
        ).unwrap();
        vault
    }

    #[tokio::test]
    async fn restore_round_trip_and_rejects_tampering() {
        let store: Arc<dyn ObjectStore> = Arc::new(object_store::memory::InMemory::new());
        let service = BackupService::from_store(store.clone(), "");

        let src = tempfile::TempDir::new().unwrap();
        let vault = vault_with_note(src.path());
        let backup = service.backup(&vault, "t").await.unwrap();

        // Round trip into a fresh location, with a stale journal lying around.
        let dst = tempfile::TempDir::new().unwrap();
        let db_path = dst.path().join("zkb.db");
        std::fs::write(&db_path, b"old").unwrap();
        std::fs::write(dst.path().join("zkb.db-journal"), b"stale").unwrap();
        service.restore(&db_path, &backup.path).await.unwrap();
        assert!(!dst.path().join("zkb.db-journal").exists());
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        let title: String = conn
            .query_row("SELECT title FROM notes WHERE id = 'n1'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(title, "Kept");
        drop(conn);

        // Tampered payload: checksum mismatch, existing db left untouched.
        let before = std::fs::read(&db_path).unwrap();
        let loc = object_store::path::Path::from(backup.path.clone());
        let mut bytes = store
            .get(&loc)
            .await
            .unwrap()
            .bytes()
            .await
            .unwrap()
            .to_vec();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xff;
        store.put(&loc, PutPayload::from(bytes)).await.unwrap();
        let err = service.restore(&db_path, &backup.path).await.unwrap_err();
        assert!(matches!(err, BackupError::Integrity(_)), "{err}");
        assert_eq!(std::fs::read(&db_path).unwrap(), before);
    }

    #[tokio::test]
    async fn restore_rejects_non_sqlite_payload_without_manifest() {
        let store: Arc<dyn ObjectStore> = Arc::new(object_store::memory::InMemory::new());
        let service = BackupService::from_store(store.clone(), "");
        let garbage =
            zstd::encode_all(&b"definitely not sqlite, just text padding......"[..], 3).unwrap();
        store
            .put(
                &object_store::path::Path::from("t/zkb-x.db.zst"),
                PutPayload::from(garbage),
            )
            .await
            .unwrap();
        let dst = tempfile::TempDir::new().unwrap();
        let db_path = dst.path().join("zkb.db");
        std::fs::write(&db_path, b"old").unwrap();
        let err = service
            .restore(&db_path, "t/zkb-x.db.zst")
            .await
            .unwrap_err();
        assert!(matches!(err, BackupError::Integrity(_)), "{err}");
        assert_eq!(std::fs::read(&db_path).unwrap(), b"old");
        assert!(!dst.path().join("zkb.db.restore.tmp").exists());
    }
}
