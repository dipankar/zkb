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

use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::thread::ThreadId;

use fs2::FileExt;

use crate::error::{StorageError, StorageResult};

/// Locks currently held by this process, keyed by lock-file path.
///
/// `flock` locks belong to an open file description, so a second `open` +
/// `flock` of the same file inside one process conflicts with the first. To
/// let a high-level operation (e.g. `promote`, `sync-mirror`, an import) hold
/// the lock while calling lower-level services that also take it, the lock is
/// re-entrant for the thread that holds it. Other threads and other processes
/// still see it as held.
struct Held {
    file: File,
    owner: ThreadId,
    depth: usize,
}

fn registry() -> &'static Mutex<HashMap<PathBuf, Held>> {
    static HELD: OnceLock<Mutex<HashMap<PathBuf, Held>>> = OnceLock::new();
    HELD.get_or_init(|| Mutex::new(HashMap::new()))
}

/// RAII guard releasing the vault write lock on drop.
pub struct WriteGuard {
    key: PathBuf,
}

impl WriteGuard {
    /// Acquire an exclusive lock on `<lock_path>`. Returns
    /// [`StorageError::VaultLocked`] when the lock is already held by another
    /// process or another thread.
    pub(crate) fn acquire(lock_path: &Path) -> StorageResult<Self> {
        Self::acquire_inner(lock_path, false)
    }

    /// Block until the lock can be acquired (use sparingly — concurrent CLI
    /// invocations should fail fast via [`Self::acquire`]).
    pub(crate) fn acquire_blocking(lock_path: &Path) -> StorageResult<Self> {
        Self::acquire_inner(lock_path, true)
    }

    fn acquire_inner(lock_path: &Path, blocking: bool) -> StorageResult<Self> {
        if let Some(parent) = lock_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        let key = lock_path
            .canonicalize()
            .unwrap_or_else(|_| lock_path.to_path_buf());
        let me = std::thread::current().id();

        {
            let mut held = registry().lock().unwrap_or_else(|e| e.into_inner());
            if let Some(entry) = held.get_mut(&key) {
                if entry.owner == me {
                    entry.depth += 1;
                    return Ok(Self { key });
                }
                if !blocking {
                    return Err(StorageError::VaultLocked {
                        path: lock_path.to_path_buf(),
                    });
                }
            }
        }

        if blocking {
            file.lock_exclusive()?;
        } else {
            match file.try_lock_exclusive() {
                Ok(()) => {}
                Err(e) if is_contended(&e) => {
                    return Err(StorageError::VaultLocked {
                        path: lock_path.to_path_buf(),
                    });
                }
                // The filesystem does not support advisory locks (some network
                // mounts). Proceed unlocked, as documented in the module docs;
                // SQLite's own locking still serialises database writes.
                Err(e) if e.kind() == ErrorKind::Unsupported => {
                    tracing::warn!("vault lock unsupported on this filesystem: {e}");
                }
                Err(e) => return Err(StorageError::Io(e)),
            }
        }

        let mut held = registry().lock().unwrap_or_else(|e| e.into_inner());
        held.insert(
            key.clone(),
            Held {
                file,
                owner: me,
                depth: 1,
            },
        );
        Ok(Self { key })
    }
}

/// `try_lock_exclusive` reports contention as `WouldBlock` on Unix and as
/// `ERROR_LOCK_VIOLATION` (33) on Windows; fs2 exposes that as
/// [`fs2::lock_contended_error`].
fn is_contended(e: &std::io::Error) -> bool {
    e.kind() == ErrorKind::WouldBlock
        || e.raw_os_error() == fs2::lock_contended_error().raw_os_error()
}

impl Drop for WriteGuard {
    fn drop(&mut self) {
        let mut held = registry().lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = held.get_mut(&self.key) {
            entry.depth -= 1;
            if entry.depth == 0 {
                if let Some(entry) = held.remove(&self.key) {
                    let _ = FileExt::unlock(&entry.file);
                }
            }
        }
    }
}

/// Convenience: derive the lock path for a vault root (`<root>/.zkb/vault.lock`).
pub fn lock_path_for(root: &Path) -> PathBuf {
    root.join(".zkb").join("vault.lock")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn reentrant_on_same_thread() {
        let dir = TempDir::new().unwrap();
        let path = lock_path_for(dir.path());
        let outer = WriteGuard::acquire(&path).unwrap();
        let inner = WriteGuard::acquire(&path).unwrap();
        drop(inner);
        // Still held by `outer`: another thread must be refused.
        let p = path.clone();
        let other = std::thread::spawn(move || WriteGuard::acquire(&p).is_err())
            .join()
            .unwrap();
        assert!(other, "lock must stay held until the outermost guard drops");
        drop(outer);
        let p = path.clone();
        let other = std::thread::spawn(move || WriteGuard::acquire(&p).is_ok())
            .join()
            .unwrap();
        assert!(other, "lock must be free after the outermost guard drops");
    }

    #[test]
    fn other_thread_gets_vault_locked() {
        let dir = TempDir::new().unwrap();
        let path = lock_path_for(dir.path());
        let _g = WriteGuard::acquire(&path).unwrap();
        let p = path.clone();
        let res = std::thread::spawn(move || {
            matches!(
                WriteGuard::acquire(&p),
                Err(StorageError::VaultLocked { .. })
            )
        })
        .join()
        .unwrap();
        assert!(res);
    }
}
