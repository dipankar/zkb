//! BLAKE3-based content-addressed storage

use std::fs;
use std::path::{Path, PathBuf};

use zkb_core::ContentHash;

use crate::error::{StorageError, StorageResult};

/// Content-addressed storage using BLAKE3 hashing
///
/// Directory structure:
/// ```text
/// cas/
/// ├── 00/
/// │   ├── 00ab3f...
/// │   └── 00cd12...
/// ├── 01/
/// └── ...
/// ```
pub struct ContentStore {
    root: PathBuf,
}

impl ContentStore {
    /// Create a new content store at the given path
    pub fn new(root: impl AsRef<Path>) -> Self {
        Self {
            root: root.as_ref().to_path_buf(),
        }
    }

    /// Initialize the content store directory
    pub fn init(&self) -> StorageResult<()> {
        fs::create_dir_all(&self.root)?;
        Ok(())
    }

    /// Store content and return its hash
    pub fn store(&self, content: &[u8]) -> StorageResult<ContentHash> {
        let hash = ContentHash::compute(content);
        let path = self.path_for_hash(&hash);

        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Only write if not already present (content-addressed = idempotent)
        if !path.exists() {
            fs::write(&path, content)?;
        }

        Ok(hash)
    }

    /// Store content from a string
    pub fn store_string(&self, content: &str) -> StorageResult<ContentHash> {
        self.store(content.as_bytes())
    }

    /// Retrieve content by hash
    pub fn get(&self, hash: &ContentHash) -> StorageResult<Vec<u8>> {
        let path = self.path_for_hash(hash);

        if !path.exists() {
            return Err(StorageError::ContentNotFound(hash.to_string()));
        }

        Ok(fs::read(&path)?)
    }

    /// Retrieve content as string
    pub fn get_string(&self, hash: &ContentHash) -> StorageResult<String> {
        let bytes = self.get(hash)?;
        String::from_utf8(bytes).map_err(|e| {
            StorageError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                e.to_string(),
            ))
        })
    }

    /// Check if content exists
    pub fn exists(&self, hash: &ContentHash) -> bool {
        self.path_for_hash(hash).exists()
    }

    /// Delete content by hash
    pub fn delete(&self, hash: &ContentHash) -> StorageResult<bool> {
        let path = self.path_for_hash(hash);

        if path.exists() {
            fs::remove_file(&path)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Get the file path for a content hash
    fn path_for_hash(&self, hash: &ContentHash) -> PathBuf {
        let prefix = hash.prefix();
        self.root.join(prefix).join(hash.as_str())
    }

    /// List all content hashes in the store
    pub fn list_all(&self) -> StorageResult<Vec<ContentHash>> {
        let mut hashes = Vec::new();

        if !self.root.exists() {
            return Ok(hashes);
        }

        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                for file_entry in fs::read_dir(&path)? {
                    let file_entry = file_entry?;
                    if let Some(name) = file_entry.file_name().to_str() {
                        hashes.push(ContentHash::from_string(name));
                    }
                }
            }
        }

        Ok(hashes)
    }

    /// Get total size of all content in bytes
    pub fn total_size(&self) -> StorageResult<u64> {
        let mut total = 0u64;

        if !self.root.exists() {
            return Ok(total);
        }

        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                for file_entry in fs::read_dir(&path)? {
                    let file_entry = file_entry?;
                    total += file_entry.metadata()?.len();
                }
            }
        }

        Ok(total)
    }

    /// Verify content integrity (re-hash and compare)
    pub fn verify(&self, hash: &ContentHash) -> StorageResult<bool> {
        let content = self.get(hash)?;
        let computed = ContentHash::compute(&content);
        Ok(computed == *hash)
    }

    /// Garbage collect orphaned content (not in provided set of valid hashes)
    pub fn gc(&self, valid_hashes: &std::collections::HashSet<String>) -> StorageResult<u64> {
        let mut freed = 0u64;

        if !self.root.exists() {
            return Ok(freed);
        }

        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let path = entry.path();

            if path.is_dir() {
                for file_entry in fs::read_dir(&path)? {
                    let file_entry = file_entry?;
                    if let Some(name) = file_entry.file_name().to_str() {
                        if !valid_hashes.contains(name) {
                            let size = file_entry.metadata()?.len();
                            fs::remove_file(file_entry.path())?;
                            freed += size;
                        }
                    }
                }
            }
        }

        Ok(freed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn create_test_store() -> (ContentStore, TempDir) {
        let dir = TempDir::new().unwrap();
        let store = ContentStore::new(dir.path().join("cas"));
        store.init().unwrap();
        (store, dir)
    }

    #[test]
    fn test_store_and_retrieve() {
        let (store, _dir) = create_test_store();

        let content = b"Hello, World!";
        let hash = store.store(content).unwrap();

        let retrieved = store.get(&hash).unwrap();
        assert_eq!(retrieved, content);
    }

    #[test]
    fn test_store_string() {
        let (store, _dir) = create_test_store();

        let content = "This is a test note\n\nWith multiple lines.";
        let hash = store.store_string(content).unwrap();

        let retrieved = store.get_string(&hash).unwrap();
        assert_eq!(retrieved, content);
    }

    #[test]
    fn test_content_deduplication() {
        let (store, _dir) = create_test_store();

        let content = b"Duplicate content";
        let hash1 = store.store(content).unwrap();
        let hash2 = store.store(content).unwrap();

        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_exists() {
        let (store, _dir) = create_test_store();

        let content = b"Test content";
        let hash = store.store(content).unwrap();

        assert!(store.exists(&hash));
        assert!(!store.exists(&ContentHash::from_string("nonexistent")));
    }

    #[test]
    fn test_delete() {
        let (store, _dir) = create_test_store();

        let content = b"Content to delete";
        let hash = store.store(content).unwrap();

        assert!(store.exists(&hash));
        assert!(store.delete(&hash).unwrap());
        assert!(!store.exists(&hash));
        assert!(!store.delete(&hash).unwrap()); // Second delete returns false
    }

    #[test]
    fn test_content_not_found() {
        let (store, _dir) = create_test_store();

        let result = store.get(&ContentHash::from_string("nonexistent"));
        assert!(matches!(result, Err(StorageError::ContentNotFound(_))));
    }

    #[test]
    fn test_verify() {
        let (store, _dir) = create_test_store();

        let content = b"Verifiable content";
        let hash = store.store(content).unwrap();

        assert!(store.verify(&hash).unwrap());
    }

    #[test]
    fn test_list_all() {
        let (store, _dir) = create_test_store();

        store.store(b"Content 1").unwrap();
        store.store(b"Content 2").unwrap();
        store.store(b"Content 3").unwrap();

        let hashes = store.list_all().unwrap();
        assert_eq!(hashes.len(), 3);
    }
}
