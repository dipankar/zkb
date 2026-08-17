//! Vault - unified interface for knowledge base storage

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cas::ContentStore;
use crate::db::Database;
use crate::error::{StorageError, StorageResult};

/// Vault configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    /// Whether to maintain readable markdown files alongside CAS
    pub with_files: bool,
    /// Default note type for new notes
    pub default_note_type: String,
    /// Default template for daily notes
    pub daily_template: Option<String>,
}

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            with_files: false,
            default_note_type: "permanent".to_string(),
            daily_template: None,
        }
    }
}

/// Unified vault interface
pub struct Vault {
    root: PathBuf,
    config: VaultConfig,
    db: Database,
    cas: ContentStore,
}

impl Vault {
    /// Initialize a new vault at the given path
    pub fn init(path: impl AsRef<Path>, config: VaultConfig) -> StorageResult<Self> {
        let root = path.as_ref().to_path_buf();
        let zkb_dir = root.join(".zkb");

        if zkb_dir.exists() {
            return Err(StorageError::AlreadyExists(root.display().to_string()));
        }

        // Create directories
        fs::create_dir_all(&zkb_dir)?;

        if config.with_files {
            fs::create_dir_all(root.join("notes"))?;
            fs::create_dir_all(root.join("attachments"))?;
        }

        // Initialize CAS
        let cas = ContentStore::new(zkb_dir.join("cas"));
        cas.init()?;

        // Initialize database
        let db = Database::open(zkb_dir.join("zkb.db"))?;

        // Write config
        let config_path = zkb_dir.join("config.toml");
        let config_str = toml_string(&config)?;
        fs::write(&config_path, config_str)?;

        Ok(Self { root, config, db, cas })
    }

    /// Open an existing vault
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let root = path.as_ref().to_path_buf();
        let zkb_dir = root.join(".zkb");

        if !zkb_dir.exists() {
            return Err(StorageError::NotInitialized);
        }

        // Load config
        let config_path = zkb_dir.join("config.toml");
        let config = if config_path.exists() {
            let config_str = fs::read_to_string(&config_path)?;
            parse_toml(&config_str)?
        } else {
            VaultConfig::default()
        };

        // Open CAS
        let cas = ContentStore::new(zkb_dir.join("cas"));

        // Open database
        let db = Database::open(zkb_dir.join("zkb.db"))?;

        Ok(Self { root, config, db, cas })
    }

    /// Check if a path contains a valid vault
    pub fn exists(path: impl AsRef<Path>) -> bool {
        path.as_ref().join(".zkb").exists()
    }

    /// Get the vault root path
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Get the .zkb directory path
    pub fn zkb_dir(&self) -> PathBuf {
        self.root.join(".zkb")
    }

    /// Get the vault configuration
    pub fn config(&self) -> &VaultConfig {
        &self.config
    }

    /// Get the database
    pub fn db(&self) -> &Database {
        &self.db
    }

    /// Get the content store
    pub fn cas(&self) -> &ContentStore {
        &self.cas
    }

    /// Get path for readable note file (if with_files is enabled)
    pub fn note_file_path(&self, slug: &str) -> Option<PathBuf> {
        if self.config.with_files {
            Some(self.root.join("notes").join(format!("{}.md", slug)))
        } else {
            None
        }
    }

    /// Get path for attachment file
    pub fn attachment_path(&self, filename: &str) -> PathBuf {
        self.root.join("attachments").join(filename)
    }

    /// Update vault configuration
    pub fn update_config(&mut self, config: VaultConfig) -> StorageResult<()> {
        let config_path = self.zkb_dir().join("config.toml");
        let config_str = toml_string(&config)?;
        fs::write(&config_path, config_str)?;
        self.config = config;
        Ok(())
    }

    /// Get vault statistics
    pub fn stats(&self) -> StorageResult<VaultStats> {
        let db_stats = self.db.stats()?;
        let cas_size = self.cas.total_size()?;

        Ok(VaultStats {
            note_count: db_stats.note_count,
            link_count: db_stats.link_count,
            tag_count: db_stats.tag_count,
            template_count: db_stats.template_count,
            sequence_count: db_stats.sequence_count,
            storage_bytes: cas_size,
        })
    }

    /// Garbage collect unreferenced content
    pub fn gc(&self) -> StorageResult<u64> {
        // Collect all valid hashes
        let mut valid_hashes = std::collections::HashSet::new();

        for hash in self.db.notes().all_content_hashes()? {
            valid_hashes.insert(hash);
        }

        for hash in self.db.templates().all_content_hashes()? {
            valid_hashes.insert(hash);
        }

        // Run GC on CAS
        self.cas.gc(&valid_hashes)
    }

    /// Verify vault integrity
    pub fn verify(&self) -> StorageResult<VerifyResult> {
        let mut result = VerifyResult::default();

        // Check all content hashes
        for hash in self.db.notes().all_content_hashes()? {
            let content_hash = zkb_core::ContentHash::from_string(&hash);
            if !self.cas.exists(&content_hash) {
                result.missing_content.push(hash);
            }
        }

        // Check for broken links
        let broken = self.db.links().find_broken()?;
        for link in broken {
            result.broken_links.push((link.source_note_id, link.target_slug));
        }

        result.valid = result.missing_content.is_empty();

        Ok(result)
    }
}

/// Vault statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultStats {
    pub note_count: u64,
    pub link_count: u64,
    pub tag_count: u64,
    pub template_count: u64,
    pub sequence_count: u64,
    pub storage_bytes: u64,
}

/// Vault verification result
#[derive(Debug, Clone, Default)]
pub struct VerifyResult {
    pub valid: bool,
    pub missing_content: Vec<String>,
    pub broken_links: Vec<(String, String)>,
}

/// Simple TOML serialization (avoiding extra dependency)
fn toml_string(config: &VaultConfig) -> StorageResult<String> {
    let mut lines = Vec::new();

    lines.push(format!("with_files = {}", config.with_files));
    lines.push(format!("default_note_type = \"{}\"", config.default_note_type));

    if let Some(ref template) = config.daily_template {
        lines.push(format!("daily_template = \"{}\"", template));
    }

    Ok(lines.join("\n"))
}

/// Simple TOML parsing
fn parse_toml(content: &str) -> StorageResult<VaultConfig> {
    let mut config = VaultConfig::default();

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if let Some((key, value)) = line.split_once('=') {
            let key = key.trim();
            let value = value.trim().trim_matches('"');

            match key {
                "with_files" => config.with_files = value == "true",
                "default_note_type" => config.default_note_type = value.to_string(),
                "daily_template" => config.daily_template = Some(value.to_string()),
                _ => {}
            }
        }
    }

    Ok(config)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_init_vault() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();

        assert!(vault.zkb_dir().exists());
        assert!(vault.zkb_dir().join("cas").exists());
        assert!(vault.zkb_dir().join("zkb.db").exists());
    }

    #[test]
    fn test_init_with_files() {
        let dir = TempDir::new().unwrap();
        let config = VaultConfig {
            with_files: true,
            ..Default::default()
        };
        let vault = Vault::init(dir.path(), config).unwrap();

        assert!(dir.path().join("notes").exists());
        assert!(dir.path().join("attachments").exists());
    }

    #[test]
    fn test_open_vault() {
        let dir = TempDir::new().unwrap();
        Vault::init(dir.path(), VaultConfig::default()).unwrap();

        let vault = Vault::open(dir.path()).unwrap();
        assert_eq!(vault.root(), dir.path());
    }

    #[test]
    fn test_not_initialized() {
        let dir = TempDir::new().unwrap();
        let result = Vault::open(dir.path());
        assert!(matches!(result, Err(StorageError::NotInitialized)));
    }

    #[test]
    fn test_already_exists() {
        let dir = TempDir::new().unwrap();
        Vault::init(dir.path(), VaultConfig::default()).unwrap();

        let result = Vault::init(dir.path(), VaultConfig::default());
        assert!(matches!(result, Err(StorageError::AlreadyExists(_))));
    }

    #[test]
    fn test_exists() {
        let dir = TempDir::new().unwrap();
        assert!(!Vault::exists(dir.path()));

        Vault::init(dir.path(), VaultConfig::default()).unwrap();
        assert!(Vault::exists(dir.path()));
    }

    #[test]
    fn test_stats() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();

        let stats = vault.stats().unwrap();
        assert_eq!(stats.note_count, 0);
    }
}
