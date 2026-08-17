//! Tag types

use serde::{Deserialize, Serialize};

/// A tag attached to notes
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Tag {
    pub id: Option<i64>,
    pub name: String,
}

impl Tag {
    /// Create a new tag with just a name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            id: None,
            name: Self::normalize(name),
        }
    }

    /// Create a tag with an ID
    pub fn with_id(id: i64, name: impl Into<String>) -> Self {
        Self {
            id: Some(id),
            name: Self::normalize(name),
        }
    }

    /// Normalize a tag name (lowercase, trim)
    pub fn normalize(name: impl Into<String>) -> String {
        name.into().trim().to_lowercase()
    }

    /// Check if a string is a valid tag name
    pub fn is_valid_name(name: &str) -> bool {
        let name = name.trim();
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
            && name.chars().next().is_some_and(|c| c.is_alphabetic())
    }
}

impl std::fmt::Display for Tag {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{}", self.name)
    }
}

/// Tag with note count (for listing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagWithCount {
    pub name: String,
    pub count: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tag_normalization() {
        assert_eq!(Tag::normalize("  Rust  "), "rust");
        assert_eq!(Tag::normalize("UPPERCASE"), "uppercase");
        assert_eq!(Tag::normalize("mixed-Case_tag"), "mixed-case_tag");
    }

    #[test]
    fn test_tag_validation() {
        assert!(Tag::is_valid_name("rust"));
        assert!(Tag::is_valid_name("my-tag"));
        assert!(Tag::is_valid_name("tag_123"));
        assert!(Tag::is_valid_name("a"));

        assert!(!Tag::is_valid_name(""));
        assert!(!Tag::is_valid_name("   "));
        assert!(!Tag::is_valid_name("123tag")); // starts with number
        assert!(!Tag::is_valid_name("tag with spaces"));
        assert!(!Tag::is_valid_name("tag@special"));
    }
}
