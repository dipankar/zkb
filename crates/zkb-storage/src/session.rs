//! Type-state session wrappers — compile-time enforcement of "writes need a lock".
//!
//! ## Lifecycle
//!
//! ```text
//!                acquire (fs2 exclusive flock)
//!                    on <vault>/.zkb/vault.lock
//!     Closed ──open──▶ ReadSession ◀──downgrade── WriteSession
//!                          │                         ▲
//!                          └──────── upgrade ────────┘
//!                                  (acquire lock)
//! ```
//!
//! - `Closed` is the type representing "vault not yet opened" (the [`Vault`]
//!   constructors transition `Closed → ReadSession` implicitly — see
//!   [`Vault::read_session`]).
//! - [`ReadSession`] is a borrow of `&Vault` with no lock held. SQLite WAL-mode
//!   readers don't need one.
//! - [`WriteSession`] is a borrow of `&Vault` plus a held [`WriteGuard`]
//!   (advisory cross-process flock). The lock is released on `Drop`.
//!
//! ## Why both the runtime guard and the type-state wrapper?
//!
//! Existing services (`NoteService`, etc.) acquire the lock internally on every
//! mutation — that's the runtime guarantee and it's already correct. The
//! type-state wrapper is **additive**: it lets a caller hold the lock across
//! many service calls (a batch write) and pass `&WriteSession` as compile-time
//! evidence that the lock is held, instead of re-acquiring per call.
//!
//! Library consumers building tools on top of `zkb-lib` get an explicit
//! transactional API surface; the CLI keeps using the simpler per-call locking
//! for one-shot mutations.
//!
//! ## Example
//!
//! ```ignore
//! use zkb_storage::Vault;
//!
//! let vault = Vault::open("/path/to/vault")?;
//! let read = vault.read_session();
//! // … do read-only work …
//!
//! let write = read.upgrade()?;     // acquires <vault>/.zkb/vault.lock
//! // batch writes; lock held for the lifetime of `write`
//! drop(write);                      // releases the lock
//! ```

use std::marker::PhantomData;

use crate::error::StorageResult;
use crate::lock::WriteGuard;
use crate::vault::Vault;

/// Phantom marker: vault has not yet been opened.
///
/// Exposed for trait bounds; you won't construct this directly. The [`Vault`]
/// constructors transition into [`ReadSession`] (i.e. the `Reader` state).
#[derive(Debug, Clone, Copy)]
pub struct Closed;

/// Phantom marker: borrow with read access only, no write lock held.
#[derive(Debug, Clone, Copy)]
pub struct Reader;

/// Phantom marker: borrow holding the cross-process write lock.
#[derive(Debug, Clone, Copy)]
pub struct Writer;

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Closed {}
    impl Sealed for super::Reader {}
    impl Sealed for super::Writer {}
}

/// Sealed marker trait identifying valid vault session states.
pub trait VaultState: sealed::Sealed {}
impl VaultState for Closed {}
impl VaultState for Reader {}
impl VaultState for Writer {}

/// Read-only session — borrowed view of a vault with no write lock held.
///
/// Cheap to construct. Reads don't conflict with concurrent readers (SQLite
/// WAL handles that), so you can hand out as many `ReadSession`s as you like.
pub struct ReadSession<'a> {
    vault: &'a Vault,
    _state: PhantomData<Reader>,
}

impl<'a> ReadSession<'a> {
    /// Wrap a `&Vault` as a read session. Equivalent to `Vault::read_session`.
    pub fn new(vault: &'a Vault) -> Self {
        Self {
            vault,
            _state: PhantomData,
        }
    }

    /// Borrow the underlying vault.
    pub fn vault(&self) -> &Vault {
        self.vault
    }

    /// Backend-agnostic read view (`zkb_core::Storage`). Convenience that
    /// matches [`Vault::storage`].
    pub fn storage(&self) -> crate::SqliteStorage<'_> {
        self.vault.storage()
    }

    /// Promote to a write session, acquiring the cross-process advisory lock.
    /// Fails fast with [`StorageError::VaultLocked`](crate::error::StorageError::VaultLocked)
    /// if another process holds the lock.
    pub fn upgrade(self) -> StorageResult<WriteSession<'a>> {
        WriteSession::acquire(self.vault)
    }
}

/// Write session — borrows the vault and holds the cross-process write lock
/// for the entire lifetime of this value.
///
/// Drop the value to release the lock. Within the session, it's safe to call
/// service mutation methods that *also* internally acquire the lock — fcntl
/// locks (the underlying mechanism on Unix) are per-process, so re-acquisition
/// from the same process is a no-op rather than a deadlock or error.
pub struct WriteSession<'a> {
    vault: &'a Vault,
    _guard: WriteGuard,
    _state: PhantomData<Writer>,
}

impl<'a> WriteSession<'a> {
    /// Acquire the write lock and wrap the vault.
    pub fn acquire(vault: &'a Vault) -> StorageResult<Self> {
        let guard = vault.lock_for_write()?;
        Ok(Self {
            vault,
            _guard: guard,
            _state: PhantomData,
        })
    }

    /// Borrow the underlying vault. Pass to existing services
    /// (`NoteService::new(session.vault())`) to perform writes within the
    /// already-held lock context.
    pub fn vault(&self) -> &Vault {
        self.vault
    }

    /// Read view (same as `ReadSession::storage`).
    pub fn storage(&self) -> crate::SqliteStorage<'_> {
        self.vault.storage()
    }

    /// Release the lock and return a `ReadSession` over the same vault.
    pub fn downgrade(self) -> ReadSession<'a> {
        // The `_guard` field is dropped here, releasing the lock.
        ReadSession::new(self.vault)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::VaultConfig;
    use tempfile::TempDir;

    #[test]
    fn read_session_does_not_hold_lock() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        let _read = vault.read_session();
        // Acquiring a write lock should still succeed — read session holds none.
        let _w = vault.lock_for_write().unwrap();
    }

    #[test]
    fn upgrade_then_downgrade_round_trip() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        let read = vault.read_session();
        let write = read.upgrade().unwrap();
        let _read_again = write.downgrade();
        // After downgrade the lock is released; another acquire works.
        let _w = vault.lock_for_write().unwrap();
    }

    #[test]
    fn write_session_grants_storage_access() {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        let write = WriteSession::acquire(&vault).unwrap();
        // Storage trait is reachable through the session.
        use zkb_core::NoteQuery;
        let storage = write.storage();
        let q = NoteQuery::default();
        assert_eq!(
            <crate::SqliteStorage as zkb_core::NoteRepository>::count(&storage, &q).unwrap(),
            0
        );
    }
}
