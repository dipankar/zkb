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

/// Note type following Zettelkasten methodology
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum NoteType {
    #[default]
    Permanent,  // Main notes with original ideas
    Fleeting,   // Quick captures, to be processed
    Literature, // Notes from sources (books, articles)
    Hub,        // Index/MOC (Map of Content) notes
    Analysis,   // Structured analysis with thesis-evidence-conclusion
    Source,     // Primary source material (papers, articles, etc.)
}

impl NoteType {
    pub fn as_str(&self) -> &'static str {
        match self {
            NoteType::Permanent => "permanent",
            NoteType::Fleeting => "fleeting",
            NoteType::Literature => "literature",
            NoteType::Hub => "hub",
            NoteType::Analysis => "analysis",
            NoteType::Source => "source",
        }
    }

    /// Check if this note type is research-related
    pub fn is_research(&self) -> bool {
        matches!(self, NoteType::Literature | NoteType::Source)
    }

    /// Check if this note type is an analysis
    pub fn is_analysis(&self) -> bool {
        matches!(self, NoteType::Analysis)
    }
}

impl std::str::FromStr for NoteType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "permanent" => Ok(NoteType::Permanent),
            "fleeting" => Ok(NoteType::Fleeting),
            "literature" => Ok(NoteType::Literature),
            "hub" => Ok(NoteType::Hub),
            "analysis" => Ok(NoteType::Analysis),
            "source" => Ok(NoteType::Source),
            _ => Err(format!("Invalid note type: {}", s)),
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

/// Core note metadata (stored in SQLite)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteMeta {
    pub id: NoteId,
    pub title: String,
    pub slug: Slug,
    pub content_hash: ContentHash,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub note_type: NoteType,
    pub source_path: Option<String>,
    pub metadata: Option<serde_json::Value>,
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
        assert_eq!(Slug::from_title("with-dashes-already").0, "with-dashes-already");
    }

    #[test]
    fn test_content_hash() {
        let content = b"Hello, World!";
        let hash = ContentHash::compute(content);
        assert!(!hash.0.is_empty());
        assert_eq!(hash.prefix().len(), 2);

        // Same content should produce same hash
        let hash2 = ContentHash::compute(content);
        assert_eq!(hash, hash2);

        // Different content should produce different hash
        let hash3 = ContentHash::compute(b"Different content");
        assert_ne!(hash, hash3);
    }

    #[test]
    fn test_note_type_parsing() {
        assert_eq!("permanent".parse::<NoteType>().unwrap(), NoteType::Permanent);
        assert_eq!("FLEETING".parse::<NoteType>().unwrap(), NoteType::Fleeting);
        assert_eq!("Literature".parse::<NoteType>().unwrap(), NoteType::Literature);
        assert_eq!("hub".parse::<NoteType>().unwrap(), NoteType::Hub);
        assert_eq!("analysis".parse::<NoteType>().unwrap(), NoteType::Analysis);
        assert_eq!("SOURCE".parse::<NoteType>().unwrap(), NoteType::Source);
        assert!("invalid".parse::<NoteType>().is_err());
    }

    #[test]
    fn test_note_type_is_research() {
        assert!(NoteType::Literature.is_research());
        assert!(NoteType::Source.is_research());
        assert!(!NoteType::Permanent.is_research());
        assert!(!NoteType::Analysis.is_research());
    }

    #[test]
    fn test_note_type_is_analysis() {
        assert!(NoteType::Analysis.is_analysis());
        assert!(!NoteType::Permanent.is_analysis());
        assert!(!NoteType::Source.is_analysis());
    }

    #[test]
    fn test_note_id_uniqueness() {
        let id1 = NoteId::new();
        let id2 = NoteId::new();
        assert_ne!(id1, id2);
    }
}
