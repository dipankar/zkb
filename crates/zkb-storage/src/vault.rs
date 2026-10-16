//! Vault - unified interface for knowledge base storage

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::db::Database;
use crate::error::{StorageError, StorageResult};

/// Vault configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultConfig {
    /// Default note type for new notes
    pub default_note_type: String,
    /// Default template for daily notes
    pub daily_template: Option<String>,
    /// Days before a fleeting note is considered stale
    #[serde(default = "default_stale_days")]
    pub fleeting_stale_days: u32,
    /// Word count limit for atomicity warnings
    #[serde(default = "default_word_limit")]
    pub atomicity_word_limit: u32,
}

fn default_stale_days() -> u32 { 3 }
fn default_word_limit() -> u32 { 300 }

impl Default for VaultConfig {
    fn default() -> Self {
        Self {
            default_note_type: "permanent".to_string(),
            daily_template: None,
            fleeting_stale_days: default_stale_days(),
            atomicity_word_limit: default_word_limit(),
        }
    }
}

/// Unified vault interface (SQLite-only storage)
pub struct Vault {
    root: PathBuf,
    config: VaultConfig,
    db: Database,
}

impl Vault {
    /// Initialize a new vault at the given path
    pub fn init(path: impl AsRef<Path>, config: VaultConfig) -> StorageResult<Self> {
        let root = path.as_ref().to_path_buf();
        let zkb_dir = root.join(".zkb");

        if zkb_dir.exists() {
            return Err(StorageError::AlreadyExists(root.display().to_string()));
        }

        // Create .zkb directory
        fs::create_dir_all(&zkb_dir)?;

        // Initialize database
        let db = Database::open(zkb_dir.join("zkb.db"))?;

        // Write config
        let config_path = zkb_dir.join("config.toml");
        let config_str = toml_string(&config)?;
        fs::write(&config_path, config_str)?;

        Ok(Self { root, config, db })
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

        // Open database (schema migration happens automatically)
        let db = Database::open(zkb_dir.join("zkb.db"))?;

        Ok(Self { root, config, db })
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

        // Get SQLite database file size
        let db_path = self.zkb_dir().join("zkb.db");
        let storage_bytes = fs::metadata(&db_path).map(|m| m.len()).unwrap_or(0);

        Ok(VaultStats {
            note_count: db_stats.note_count,
            link_count: db_stats.link_count,
            tag_count: db_stats.tag_count,
            template_count: db_stats.template_count,
            sequence_count: db_stats.sequence_count,
            storage_bytes,
        })
    }

    /// Verify vault integrity
    pub fn verify(&self) -> StorageResult<VerifyResult> {
        let mut result = VerifyResult::default();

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

    lines.push(format!("default_note_type = \"{}\"", config.default_note_type));
    lines.push(format!("fleeting_stale_days = {}", config.fleeting_stale_days));
    lines.push(format!("atomicity_word_limit = {}", config.atomicity_word_limit));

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
                "default_note_type" => config.default_note_type = value.to_string(),
                "daily_template" => config.daily_template = Some(value.to_string()),
                "fleeting_stale_days" => {
                    config.fleeting_stale_days = value.parse().unwrap_or(default_stale_days());
                }
                "atomicity_word_limit" => {
                    config.atomicity_word_limit = value.parse().unwrap_or(default_word_limit());
                }
                // Ignore legacy keys
                "with_files" => {}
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
        assert!(vault.zkb_dir().join("zkb.db").exists());
        // No CAS directory for new vaults
        assert!(!vault.zkb_dir().join("cas").exists());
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

    #[test]
    fn test_config_defaults() {
        let config = VaultConfig::default();
        assert_eq!(config.fleeting_stale_days, 3);
        assert_eq!(config.atomicity_word_limit, 300);
        assert_eq!(config.default_note_type, "permanent");
    }
}
