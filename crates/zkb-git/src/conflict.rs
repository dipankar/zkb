//! Detect git conflict markers in mirror files.

use std::path::Path;

use std::sync::LazyLock;

use regex::Regex;

use crate::error::{GitError, GitResult};

// Constant patterns: a failure here is a programming error caught by tests.
#[allow(clippy::unwrap_used)]
static CONFLICT_START: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^<<<<<<<\s").unwrap());
#[allow(clippy::unwrap_used)]
static CONFLICT_MID: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^=======\s*$").unwrap());
#[allow(clippy::unwrap_used)]
static CONFLICT_END: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^>>>>>>>\s").unwrap());

/// Check whether a file contains git conflict markers.
pub fn has_conflict_markers(content: &str) -> bool {
    for line in content.lines() {
        if CONFLICT_START.is_match(line)
            || CONFLICT_MID.is_match(line)
            || CONFLICT_END.is_match(line)
        {
            return true;
        }
    }
    false
}

/// Scan a single mirror file for conflict markers.
/// Returns `Ok(())` if clean, `Err(GitError::ConflictMarkers)` if markers found.
pub fn check_file(path: &Path, slug: &str) -> GitResult<()> {
    let content = std::fs::read_to_string(path)?;
    if has_conflict_markers(&content) {
        Err(GitError::ConflictMarkers {
            slug: slug.to_string(),
            path: path.to_path_buf(),
        })
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_conflict_markers() {
        assert!(!has_conflict_markers("# Hello\n\nThis is fine."));
    }

    #[test]
    fn detects_start_marker() {
        assert!(has_conflict_markers(
            "<<<<<<< HEAD\nA\n=======\nB\n>>>>>>> branch"
        ));
    }

    #[test]
    fn detects_separator_only() {
        assert!(has_conflict_markers("some text\n=======\nmore text"));
    }

    #[test]
    fn detects_end_marker() {
        assert!(has_conflict_markers(">>>>>>> branch-name"));
    }

    #[test]
    fn no_false_positive_in_body() {
        assert!(!has_conflict_markers(
            "This <<<<<<< is just a markdown arrow."
        ));
    }
}
