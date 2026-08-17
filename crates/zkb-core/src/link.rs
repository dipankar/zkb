//! Wiki-link and citation types

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::note::Slug;

/// Type of link between notes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LinkType {
    /// Regular wiki-link: [[target]]
    #[default]
    Wiki,
    /// Citation link: [[^source]]
    Citation,
}

impl LinkType {
    pub fn as_str(&self) -> &'static str {
        match self {
            LinkType::Wiki => "wiki",
            LinkType::Citation => "citation",
        }
    }
}

impl fmt::Display for LinkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for LinkType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "wiki" => Ok(LinkType::Wiki),
            "citation" => Ok(LinkType::Citation),
            _ => Err(()),
        }
    }
}

/// Parsed wiki-link or citation from content
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WikiLink {
    /// Target note slug
    pub target_slug: Slug,
    /// Optional display text (from [[target|display]])
    pub display_text: Option<String>,
    /// Line number where the link appears (1-indexed)
    pub line_number: u32,
    /// Surrounding context (the line containing the link)
    pub context: Option<String>,
    /// Type of link (wiki or citation)
    #[serde(default)]
    pub link_type: LinkType,
}

impl WikiLink {
    /// Create a new wiki-link
    pub fn new(target: impl Into<String>, line_number: u32) -> Self {
        Self {
            target_slug: Slug::from_title(&target.into()),
            display_text: None,
            line_number,
            context: None,
            link_type: LinkType::Wiki,
        }
    }

    /// Create a new citation link
    pub fn citation(target: impl Into<String>, line_number: u32) -> Self {
        Self {
            target_slug: Slug::from_title(&target.into()),
            display_text: None,
            line_number,
            context: None,
            link_type: LinkType::Citation,
        }
    }

    /// Create with display text
    pub fn with_display_text(mut self, text: impl Into<String>) -> Self {
        self.display_text = Some(text.into());
        self
    }

    /// Create with context
    pub fn with_context(mut self, context: impl Into<String>) -> Self {
        self.context = Some(context.into());
        self
    }

    /// Create with link type
    pub fn with_link_type(mut self, link_type: LinkType) -> Self {
        self.link_type = link_type;
        self
    }

    /// Check if this is a citation link
    pub fn is_citation(&self) -> bool {
        self.link_type == LinkType::Citation
    }

    /// Check if this is a wiki link
    pub fn is_wiki(&self) -> bool {
        self.link_type == LinkType::Wiki
    }
}

/// Link information for API responses
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkInfo {
    pub target_slug: String,
    pub target_title: Option<String>,
    pub display_text: Option<String>,
    pub exists: bool,
    #[serde(default)]
    pub link_type: LinkType,
}

/// Backlink information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BacklinkInfo {
    pub source_id: String,
    pub source_slug: String,
    pub source_title: String,
    pub context: Option<String>,
    pub line_number: Option<u32>,
}
