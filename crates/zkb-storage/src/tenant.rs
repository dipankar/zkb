//! Tenant registry for multi-vault management
//!
//! Manages multiple knowledge bases (tenants) under a root directory.
//! Each tenant is a standalone vault with its own SQLite database.

use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::error::{StorageError, StorageResult};
use crate::vault::{Vault, VaultConfig};

/// Tenant metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tenant {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub last_accessed: Option<String>,
    pub last_backup: Option<String>,
    pub backup_url: Option<String>,
}

/// Registry managing multiple tenant vaults
pub struct TenantRegistry {
    root: PathBuf,
    db: Connection,
}

/// Regex pattern for valid tenant names: lowercase alphanumeric + hyphens, 2+ chars
fn is_valid_tenant_name(name: &str) -> bool {
    if name.len() < 2 || name.len() > 64 {
        return false;
    }
    let chars: Vec<char> = name.chars().collect();
    // Must start and end with alphanumeric
    if !chars[0].is_ascii_lowercase() && !chars[0].is_ascii_digit() {
        return false;
    }
    if !chars[chars.len() - 1].is_ascii_lowercase() && !chars[chars.len() - 1].is_ascii_digit() {
        return false;
    }
    // Middle chars can be alphanumeric or hyphens
    chars
        .iter()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '-')
}

const REGISTRY_SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS tenants (
    id TEXT PRIMARY KEY,
    name TEXT UNIQUE NOT NULL,
    description TEXT,
    created_at TEXT NOT NULL,
    last_accessed TEXT,
    last_backup TEXT,
    backup_url TEXT
);
"#;

impl TenantRegistry {
    /// Open or create the tenant registry at the given root path
    pub fn open(root: impl AsRef<Path>) -> StorageResult<Self> {
        let root = root.as_ref().to_path_buf();

        // Create root and vaults directory
        let vaults_dir = root.join("vaults");
        fs::create_dir_all(&vaults_dir)?;

        // Open/create tenants.db
        let db_path = root.join("tenants.db");
        let db = Connection::open(&db_path)?;
        db.execute_batch("PRAGMA foreign_keys = ON;")?;
        db.execute_batch(REGISTRY_SCHEMA)?;

        Ok(Self { root, db })
    }

    /// Get the root directory path
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Get the vaults directory path
    pub fn vaults_dir(&self) -> PathBuf {
        self.root.join("vaults")
    }

    /// Get the vault directory path for a tenant (without opening)
    pub fn vault_path(&self, name: &str) -> PathBuf {
        self.vaults_dir().join(name)
    }

    /// Create a new tenant with its vault
    pub fn create_tenant(&self, name: &str, description: Option<&str>) -> StorageResult<Tenant> {
        // Validate name
        if !is_valid_tenant_name(name) {
            return Err(StorageError::InvalidTenantName(format!(
                "'{}': must be 2-64 chars, lowercase alphanumeric + hyphens, start/end with alphanumeric",
                name
            )));
        }

        // Check if exists
        if self.get_tenant(name)?.is_some() {
            return Err(StorageError::TenantAlreadyExists(name.to_string()));
        }

        let id = ulid::Ulid::new().to_string();
        let now = Utc::now().to_rfc3339();

        // Create vault directory and initialize
        let vault_path = self.vault_path(name);
        Vault::init(&vault_path, VaultConfig::default())?;

        // Insert into registry
        self.db.execute(
            "INSERT INTO tenants (id, name, description, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![id, name, description, now],
        )?;

        Ok(Tenant {
            id,
            name: name.to_string(),
            description: description.map(String::from),
            created_at: now,
            last_accessed: None,
            last_backup: None,
            backup_url: None,
        })
    }

    /// List all tenants
    pub fn list_tenants(&self) -> StorageResult<Vec<Tenant>> {
        let mut stmt = self.db.prepare(
            "SELECT id, name, description, created_at, last_accessed, last_backup, backup_url
             FROM tenants ORDER BY name",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(Tenant {
                id: row.get(0)?,
                name: row.get(1)?,
                description: row.get(2)?,
                created_at: row.get(3)?,
                last_accessed: row.get(4)?,
                last_backup: row.get(5)?,
                backup_url: row.get(6)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Get a tenant by name
    pub fn get_tenant(&self, name: &str) -> StorageResult<Option<Tenant>> {
        let result = self.db.query_row(
            "SELECT id, name, description, created_at, last_accessed, last_backup, backup_url
             FROM tenants WHERE name = ?1",
            params![name],
            |row| {
                Ok(Tenant {
                    id: row.get(0)?,
                    name: row.get(1)?,
                    description: row.get(2)?,
                    created_at: row.get(3)?,
                    last_accessed: row.get(4)?,
                    last_backup: row.get(5)?,
                    backup_url: row.get(6)?,
                })
            },
        );

        match result {
            Ok(tenant) => Ok(Some(tenant)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Delete a tenant
    pub fn delete_tenant(&self, name: &str, force: bool) -> StorageResult<bool> {
        let tenant = self.get_tenant(name)?;
        if tenant.is_none() {
            return Err(StorageError::TenantNotFound(name.to_string()));
        }

        // Remove from registry
        self.db
            .execute("DELETE FROM tenants WHERE name = ?1", params![name])?;

        // Optionally remove vault directory
        if force {
            let vault_path = self.vault_path(name);
            if vault_path.exists() {
                fs::remove_dir_all(&vault_path)?;
            }
        }

        Ok(true)
    }

    /// Open a tenant's vault
    pub fn open_vault(&self, name: &str) -> StorageResult<Vault> {
        let _tenant = self
            .get_tenant(name)?
            .ok_or_else(|| StorageError::TenantNotFound(name.to_string()))?;

        let vault_path = self.vault_path(name);
        let vault = Vault::open(&vault_path)?;

        // Update last accessed
        let now = Utc::now().to_rfc3339();
        self.db.execute(
            "UPDATE tenants SET last_accessed = ?1 WHERE name = ?2",
            params![now, name],
        )?;

        Ok(vault)
    }

    /// Update backup metadata for a tenant
    pub fn update_backup_metadata(&self, name: &str, url: &str) -> StorageResult<()> {
        let now = Utc::now().to_rfc3339();
        self.db.execute(
            "UPDATE tenants SET last_backup = ?1, backup_url = ?2 WHERE name = ?3",
            params![now, url, name],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup() -> (TenantRegistry, TempDir) {
        let dir = TempDir::new().unwrap();
        let registry = TenantRegistry::open(dir.path()).unwrap();
        (registry, dir)
    }

    #[test]
    fn test_create_tenant() {
        let (reg, _dir) = setup();

        let tenant = reg.create_tenant("research", Some("My research")).unwrap();
        assert_eq!(tenant.name, "research");
        assert_eq!(tenant.description, Some("My research".to_string()));
        assert!(!tenant.id.is_empty());
    }

    #[test]
    fn test_list_tenants() {
        let (reg, _dir) = setup();

        reg.create_tenant("alpha", None).unwrap();
        reg.create_tenant("beta", None).unwrap();
        reg.create_tenant("gamma", None).unwrap();

        let tenants = reg.list_tenants().unwrap();
        assert_eq!(tenants.len(), 3);
        assert_eq!(tenants[0].name, "alpha");
        assert_eq!(tenants[1].name, "beta");
        assert_eq!(tenants[2].name, "gamma");
    }

    #[test]
    fn test_duplicate_tenant() {
        let (reg, _dir) = setup();

        reg.create_tenant("research", None).unwrap();
        let result = reg.create_tenant("research", None);
        assert!(matches!(result, Err(StorageError::TenantAlreadyExists(_))));
    }

    #[test]
    fn test_invalid_tenant_name() {
        let (reg, _dir) = setup();

        assert!(reg.create_tenant("a", None).is_err()); // too short
        assert!(reg.create_tenant("A-bad", None).is_err()); // uppercase
        assert!(reg.create_tenant("-bad", None).is_err()); // starts with hyphen
        assert!(reg.create_tenant("bad-", None).is_err()); // ends with hyphen
        assert!(reg.create_tenant("has space", None).is_err());
    }

    #[test]
    fn test_open_vault() {
        let (reg, _dir) = setup();

        reg.create_tenant("test-vault", None).unwrap();
        let vault = reg.open_vault("test-vault").unwrap();

        // Vault should be functional
        let stats = vault.stats().unwrap();
        assert_eq!(stats.note_count, 0);
    }

    #[test]
    fn test_open_nonexistent_tenant() {
        let (reg, _dir) = setup();

        let result = reg.open_vault("nonexistent");
        assert!(matches!(result, Err(StorageError::TenantNotFound(_))));
    }

    #[test]
    fn test_delete_tenant() {
        let (reg, _dir) = setup();

        reg.create_tenant("to-delete", None).unwrap();
        assert!(reg.delete_tenant("to-delete", true).unwrap());
        assert!(reg.get_tenant("to-delete").unwrap().is_none());
    }

    #[test]
    fn test_delete_nonexistent() {
        let (reg, _dir) = setup();

        let result = reg.delete_tenant("nonexistent", false);
        assert!(matches!(result, Err(StorageError::TenantNotFound(_))));
    }

    #[test]
    fn test_vault_path() {
        let (reg, dir) = setup();

        let path = reg.vault_path("research");
        assert_eq!(path, dir.path().join("vaults").join("research"));
    }

    #[test]
    fn test_valid_tenant_names() {
        assert!(is_valid_tenant_name("ab"));
        assert!(is_valid_tenant_name("research"));
        assert!(is_valid_tenant_name("my-project"));
        assert!(is_valid_tenant_name("project-2024"));
        assert!(is_valid_tenant_name("a1"));
    }

    #[test]
    fn test_invalid_tenant_names() {
        assert!(!is_valid_tenant_name("a")); // too short
        assert!(!is_valid_tenant_name("")); // empty
        assert!(!is_valid_tenant_name("ABC")); // uppercase
        assert!(!is_valid_tenant_name("-abc")); // starts with hyphen
        assert!(!is_valid_tenant_name("abc-")); // ends with hyphen
        assert!(!is_valid_tenant_name("has space"));
        assert!(!is_valid_tenant_name("has.dot"));
    }
}
