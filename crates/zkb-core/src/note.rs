//! Note domain types

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::link::WikiLink;

/// Unique note identifier (ULID for time-ordering)
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NoteId(pub String);

impl NoteId {
    /// Create a new ULID-based note ID
    pub fn new() -> Self {
        Self(ulid::Ulid::new().to_string())
    }

    /// Create from an existing string
    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Get the inner string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for NoteId {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for NoteId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for NoteId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// URL-friendly note slug
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Slug(pub String);

impl Slug {
    /// Create a slug from a title
    pub fn from_title(title: &str) -> Self {
        let slug = title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        Self(slug)
    }

    /// Create from an existing string (no transformation)
    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Get the inner string
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Slug {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Slug {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Note type following strict Zettelkasten methodology
/// (Kadavy "Digital Zettelkasten" 2021, Ahrens "How to Take Smart Notes" 2017)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NoteType {
    /// Main notes with original, atomic ideas -- the core of the system
    #[default]
    Permanent,
    /// Quick captures, temporary -- must be processed or discarded
    Fleeting,
    /// Notes from reading sources -- paraphrased, with source reference
    Literature,
    /// Meta-notes organizing clusters of permanent notes (MOC/Index)
    Structure,
}

impl NoteType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NoteType::Permanent => "permanent",
            NoteType::Fleeting => "fleeting",
            NoteType::Literature => "literature",
            NoteType::Structure => "structure",
        }
    }

    /// Check if this note type is research-related
    pub fn is_research(&self) -> bool {
        matches!(self, NoteType::Literature)
    }

    /// Check if this note type can be promoted
    pub fn can_promote_to(&self, target: NoteType) -> bool {
        matches!(
            (self, target),
            (NoteType::Fleeting, NoteType::Literature)
                | (NoteType::Fleeting, NoteType::Permanent)
                | (NoteType::Literature, NoteType::Permanent)
        )
    }
}

impl std::str::FromStr for NoteType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "permanent" => Ok(NoteType::Permanent),
            "fleeting" => Ok(NoteType::Fleeting),
            "literature" => Ok(NoteType::Literature),
            "structure" => Ok(NoteType::Structure),
            _ => Err(format!(
                "Invalid note type: {}. Valid: permanent, fleeting, literature, structure",
                s
            )),
        }
    }
}

impl std::fmt::Display for NoteType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// BLAKE3 content hash
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ContentHash(pub String);

impl ContentHash {
    /// Compute hash from content bytes
    pub fn compute(content: &[u8]) -> Self {
        let hash = blake3::hash(content);
        Self(hash.to_hex().to_string())
    }

    /// Create from an existing hash string
    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    /// Get the inner string
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Get the first two characters (for CAS directory)
    pub fn prefix(&self) -> &str {
        &self.0[..2.min(self.0.len())]
    }
}

impl std::fmt::Display for ContentHash {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for ContentHash {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

/// Folgezettel ID -- Luhmann-style branching address for thought threads
/// Format: alternating numbers and lowercase letters, e.g. "1", "1a", "1a1", "2b3"
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Folgezettel(pub String);

impl Folgezettel {
    /// Validate and create a Folgezettel ID
    pub fn new(s: impl Into<String>) -> Result<Self, String> {
        let s = s.into();
        if s.is_empty() {
            return Err("Folgezettel ID cannot be empty".to_string());
        }
        // Must match pattern: number (letter number)* or number (letter number)* letter
        // e.g., "1", "1a", "1a1", "1a1b", "23c4"
        let mut expect_digit = true;
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if expect_digit {
                if !c.is_ascii_digit() {
                    return Err(format!("Expected digit at position, got '{}'", c));
                }
                // Consume remaining digits
                while chars.peek().is_some_and(|c| c.is_ascii_digit()) {
                    chars.next();
                }
                expect_digit = false;
            } else {
                if !c.is_ascii_lowercase() {
                    return Err(format!("Expected lowercase letter, got '{}'", c));
                }
                expect_digit = true;
            }
        }
        Ok(Self(s))
    }

    /// Create without validation (for DB reads where data is trusted)
    pub fn from_string(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Get the parent Folgezettel (e.g., "1a1" -> "1a", "1a" -> "1")
    pub fn parent(&self) -> Option<Self> {
        let s = &self.0;
        if s.len() <= 1 {
            return None;
        }
        // Remove last segment (trailing digits or trailing letter)
        let last = s.chars().last()?;
        if last.is_ascii_digit() {
            // Remove trailing digits
            let pos = s.rfind(|c: char| !c.is_ascii_digit())?;
            Some(Self(s[..=pos].to_string()))
        } else {
            // Remove trailing letter
            Some(Self(s[..s.len() - 1].to_string()))
        }
    }

    /// Get the depth (number of segments). "1" = 1, "1a" = 2, "1a1" = 3
    pub fn depth(&self) -> usize {
        let mut depth = 0;
        let mut in_digits = false;
        for c in self.0.chars() {
            if c.is_ascii_digit() {
                if !in_digits {
                    depth += 1;
                    in_digits = true;
                }
            } else {
                depth += 1;
                in_digits = false;
            }
        }
        depth
    }
}

impl std::fmt::Display for Folgezettel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Core note metadata (stored in SQLite)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteMeta {
    pub id: NoteId,
    pub title: String,
    pub slug: Slug,
    pub content_hash: Option<ContentHash>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub note_type: NoteType,
    pub source_path: Option<String>,
    pub metadata: Option<serde_json::Value>,
    /// Luhmann-style branching address
    pub folgezettel_id: Option<String>,
    /// Source URL for literature notes
    pub source_url: Option<String>,
    /// Source authors for literature notes
    #[serde(default)]
    pub source_authors: Vec<String>,
    /// ID of the note this was promoted from
    pub promoted_from: Option<NoteId>,
    /// When promotion occurred
    pub promoted_at: Option<DateTime<Utc>>,
}

/// Full note with content
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    #[serde(flatten)]
    pub meta: NoteMeta,
    pub content: String,
    pub tags: Vec<String>,
    pub outgoing_links: Vec<WikiLink>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_slug_from_title() {
        assert_eq!(Slug::from_title("Hello World").0, "hello-world");
        assert_eq!(Slug::from_title("My First Note!").0, "my-first-note");
        assert_eq!(
            Slug::from_title("  Multiple   Spaces  ").0,
            "multiple-spaces"
        );
        assert_eq!(Slug::from_title("CamelCase").0, "camelcase");
        assert_eq!(
            Slug::from_title("with-dashes-already").0,
            "with-dashes-already"
        );
    }

    #[test]
    fn test_content_hash() {
        let content = b"Hello, World!";
        let hash = ContentHash::compute(content);
        assert!(!hash.0.is_empty());
        assert_eq!(hash.prefix().len(), 2);

        let hash2 = ContentHash::compute(content);
        assert_eq!(hash, hash2);

        let hash3 = ContentHash::compute(b"Different content");
        assert_ne!(hash, hash3);
    }

    #[test]
    fn test_note_type_parsing() {
        assert_eq!(
            "permanent".parse::<NoteType>().unwrap(),
            NoteType::Permanent
        );
        assert_eq!("FLEETING".parse::<NoteType>().unwrap(), NoteType::Fleeting);
        assert_eq!(
            "Literature".parse::<NoteType>().unwrap(),
            NoteType::Literature
        );
        assert_eq!(
            "structure".parse::<NoteType>().unwrap(),
            NoteType::Structure
        );
        assert!("hub".parse::<NoteType>().is_err());
        assert!("invalid".parse::<NoteType>().is_err());
    }

    #[test]
    fn test_note_type_is_research() {
        assert!(NoteType::Literature.is_research());
        assert!(!NoteType::Permanent.is_research());
        assert!(!NoteType::Structure.is_research());
    }

    #[test]
    fn test_note_type_promotion() {
        assert!(NoteType::Fleeting.can_promote_to(NoteType::Permanent));
        assert!(NoteType::Fleeting.can_promote_to(NoteType::Literature));
        assert!(NoteType::Literature.can_promote_to(NoteType::Permanent));
        assert!(!NoteType::Permanent.can_promote_to(NoteType::Fleeting));
        assert!(!NoteType::Structure.can_promote_to(NoteType::Permanent));
    }

    #[test]
    fn test_note_id_uniqueness() {
        let id1 = NoteId::new();
        let id2 = NoteId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_folgezettel_valid() {
        assert!(Folgezettel::new("1").is_ok());
        assert!(Folgezettel::new("1a").is_ok());
        assert!(Folgezettel::new("1a1").is_ok());
        assert!(Folgezettel::new("1a1b").is_ok());
        assert!(Folgezettel::new("23c4").is_ok());
        assert!(Folgezettel::new("100").is_ok());
    }

    #[test]
    fn test_folgezettel_invalid() {
        assert!(Folgezettel::new("").is_err());
        assert!(Folgezettel::new("a").is_err());
        assert!(Folgezettel::new("1A").is_err());
        assert!(Folgezettel::new("1ab").is_err());
    }

    #[test]
    fn test_folgezettel_parent() {
        assert_eq!(Folgezettel::new("1a1").unwrap().parent().unwrap().0, "1a");
        assert_eq!(Folgezettel::new("1a").unwrap().parent().unwrap().0, "1");
        assert!(Folgezettel::new("1").unwrap().parent().is_none());
    }

    #[test]
    fn test_folgezettel_depth() {
        assert_eq!(Folgezettel::new("1").unwrap().depth(), 1);
        assert_eq!(Folgezettel::new("1a").unwrap().depth(), 2);
        assert_eq!(Folgezettel::new("1a1").unwrap().depth(), 3);
        assert_eq!(Folgezettel::new("1a1b").unwrap().depth(), 4);
    }
}
