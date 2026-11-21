//! Cross-process advisory write lock for a vault.
//!
//! The lock file lives at `<vault>/.zkb/vault.lock`. Acquiring an exclusive lock
//! is best-effort — on platforms that don't support `flock`, the call returns
//! a [`WriteGuard`] anyway so writes still proceed (single-process correctness
//! is then enforced only by SQLite's own busy-handler).
//!
//! ## Usage
//!
//! Services call [`Vault::lock_for_write`] at the entry point of any write
//! method and bind the returned guard to a local `_guard`. The guard releases
//! the lock when dropped.
//!
//! ```ignore
//! let _guard = vault.lock_for_write()?;   // dropped at end of scope
//! db.notes().create(...)?;
//! ```

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use fs2::FileExt;

use crate::error::{StorageError, StorageResult};

/// RAII guard releasing the vault write lock on drop.
pub struct WriteGuard {
    file: File,
}

impl WriteGuard {
    /// Acquire an exclusive lock on `<lock_path>`. Returns
    /// [`StorageError::VaultLocked`] when the lock is already held.
    pub(crate) fn acquire(lock_path: &Path) -> StorageResult<Self> {
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;

        match file.try_lock_exclusive() {
            Ok(()) => Ok(Self { file }),
            Err(_) => Err(StorageError::VaultLocked {
                path: lock_path.to_path_buf(),
            }),
        }
    }

    /// Block until the lock can be acquired (use sparingly — concurrent CLI
    /// invocations should fail fast via [`Self::acquire`]).
    pub(crate) fn acquire_blocking(lock_path: &Path) -> StorageResult<Self> {
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        file.lock_exclusive()
            .map_err(|e| StorageError::Io(e))?;
        Ok(Self { file })
    }
}

impl Drop for WriteGuard {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}

/// Convenience: derive the lock path for a vault root (`<root>/.zkb/vault.lock`).
pub fn lock_path_for(root: &Path) -> PathBuf {
    root.join(".zkb").join("vault.lock")
}
