//! Root directory resolution for the zkb registry
//!
//! Priority: explicit path > ZKB_ROOT env > ~/.zkb/

use std::path::{Path, PathBuf};

use crate::error::{StorageError, StorageResult};

/// Resolve the zkb root directory.
///
/// Priority:
/// 1. Explicit path (from --root flag)
/// 2. ZKB_ROOT environment variable
/// 3. ~/.zkb/ (default)
pub fn resolve_root(explicit: Option<&Path>) -> StorageResult<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path.to_path_buf());
    }

    if let Ok(env_root) = std::env::var("ZKB_ROOT") {
        return Ok(PathBuf::from(env_root));
    }

    dirs::home_dir()
        .map(|h| h.join(".zkb"))
        .ok_or_else(|| StorageError::Io(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "Cannot determine home directory",
        )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_explicit_path() {
        let path = PathBuf::from("/tmp/my-zkb");
        let result = resolve_root(Some(&path)).unwrap();
        assert_eq!(result, path);
    }

    #[test]
    fn test_default_uses_home() {
        // Only test if ZKB_ROOT is not set
        if std::env::var("ZKB_ROOT").is_err() {
            let result = resolve_root(None).unwrap();
            assert!(result.to_string_lossy().ends_with(".zkb"));
        }
    }
}
