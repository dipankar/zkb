//! Research and analysis types
//!
//! Types for tracking research status, source metadata, and structured analysis.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Research status for tracking reading/processing workflow
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ResearchStatus {
    /// Not yet read
    #[default]
    Unread,
    /// Currently reading/reviewing
    Reading,
    /// Finished reading, notes taken
    Processed,
    /// Verified and validated
    Verified,
}

impl ResearchStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            ResearchStatus::Unread => "unread",
            ResearchStatus::Reading => "reading",
            ResearchStatus::Processed => "processed",
            ResearchStatus::Verified => "verified",
        }
    }

    /// Get all status values in workflow order
    pub fn all() -> &'static [ResearchStatus] {
        &[
            ResearchStatus::Unread,
            ResearchStatus::Reading,
            ResearchStatus::Processed,
            ResearchStatus::Verified,
        ]
    }
}

impl fmt::Display for ResearchStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl FromStr for ResearchStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "unread" => Ok(ResearchStatus::Unread),
            "reading" => Ok(ResearchStatus::Reading),
            "processed" => Ok(ResearchStatus::Processed),
            "verified" => Ok(ResearchStatus::Verified),
            _ => Err(format!("Unknown research status: {}", s)),
        }
    }
}

/// Record of a status change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusChange {
    /// The status that was set
    pub status: ResearchStatus,
    /// When the change occurred (ISO 8601)
    pub at: String,
    /// Optional note about the change
    pub note: Option<String>,
}

/// Source metadata for literature/reference notes
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SourceMetadata {
    /// URL of the source
    pub url: Option<String>,
    /// Authors of the source
    #[serde(default)]
    pub authors: Vec<String>,
    /// Publication date
    pub date: Option<String>,
    /// Confidence in the source content (1-5)
    pub confidence: Option<u8>,
    /// Reliability of the source itself (1-5)
    pub reliability: Option<u8>,
    /// DOI if available
    pub doi: Option<String>,
    /// Publisher
    pub publisher: Option<String>,
}

impl SourceMetadata {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    pub fn with_authors(mut self, authors: Vec<String>) -> Self {
        self.authors = authors;
        self
    }

    pub fn with_date(mut self, date: impl Into<String>) -> Self {
        self.date = Some(date.into());
        self
    }

    pub fn with_confidence(mut self, confidence: u8) -> Self {
        self.confidence = Some(confidence.clamp(1, 5));
        self
    }

    pub fn with_reliability(mut self, reliability: u8) -> Self {
        self.reliability = Some(reliability.clamp(1, 5));
        self
    }

    /// Parse authors from comma-separated string
    pub fn parse_authors(s: &str) -> Vec<String> {
        s.split(',')
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect()
    }
}

/// Complete research metadata for a note
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResearchMeta {
    /// Current research status
    #[serde(default)]
    pub research_status: ResearchStatus,
    /// History of status changes
    #[serde(default)]
    pub status_history: Vec<StatusChange>,
    /// Whether the research is archived
    #[serde(default)]
    pub archived: bool,
    /// Source metadata
    #[serde(default)]
    pub source: SourceMetadata,
}

impl ResearchMeta {
    pub fn new() -> Self {
        Self::default()
    }

    /// Transition to a new status
    pub fn transition(&mut self, new_status: ResearchStatus) {
        self.transition_with_note(new_status, None);
    }

    /// Transition to a new status with an optional note
    pub fn transition_with_note(&mut self, new_status: ResearchStatus, note: Option<String>) {
        // Record the change
        self.status_history.push(StatusChange {
            status: new_status,
            at: chrono::Utc::now().to_rfc3339(),
            note,
        });
        self.research_status = new_status;
    }

    /// Archive the research
    pub fn archive(&mut self) {
        self.archived = true;
    }

    /// Unarchive the research
    pub fn unarchive(&mut self) {
        self.archived = false;
    }

    /// Set source metadata
    pub fn with_source(mut self, source: SourceMetadata) -> Self {
        self.source = source;
        self
    }
}

/// Evidence item in an analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceItem {
    /// Citation link (e.g., "[[^source-name]]")
    pub citation: String,
    /// The claim being supported
    pub claim: String,
    /// Confidence in this evidence (1-5)
    pub confidence: Option<u8>,
}

impl EvidenceItem {
    pub fn new(citation: impl Into<String>, claim: impl Into<String>) -> Self {
        Self {
            citation: citation.into(),
            claim: claim.into(),
            confidence: None,
        }
    }

    pub fn with_confidence(mut self, confidence: u8) -> Self {
        self.confidence = Some(confidence.clamp(1, 5));
        self
    }
}

/// Structured analysis with thesis-evidence-conclusion format
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AnalysisStructure {
    /// Main thesis or argument
    pub thesis: Option<String>,
    /// Summary conclusion
    pub conclusion: Option<String>,
    /// Evidence items supporting the thesis
    #[serde(default)]
    pub evidence: Vec<EvidenceItem>,
}

impl AnalysisStructure {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_thesis(mut self, thesis: impl Into<String>) -> Self {
        self.thesis = Some(thesis.into());
        self
    }

    pub fn with_conclusion(mut self, conclusion: impl Into<String>) -> Self {
        self.conclusion = Some(conclusion.into());
        self
    }

    pub fn add_evidence(&mut self, evidence: EvidenceItem) {
        self.evidence.push(evidence);
    }

    pub fn with_evidence(mut self, evidence: Vec<EvidenceItem>) -> Self {
        self.evidence = evidence;
        self
    }
}

/// Research pipeline statistics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PipelineStats {
    pub unread: u64,
    pub reading: u64,
    pub processed: u64,
    pub verified: u64,
    pub archived: u64,
    pub total: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_research_status_parsing() {
        assert_eq!(ResearchStatus::from_str("unread").unwrap(), ResearchStatus::Unread);
        assert_eq!(ResearchStatus::from_str("READING").unwrap(), ResearchStatus::Reading);
        assert_eq!(ResearchStatus::from_str("Processed").unwrap(), ResearchStatus::Processed);
        assert_eq!(ResearchStatus::from_str("verified").unwrap(), ResearchStatus::Verified);
        assert!(ResearchStatus::from_str("invalid").is_err());
    }

    #[test]
    fn test_research_meta_transition() {
        let mut meta = ResearchMeta::new();
        assert_eq!(meta.research_status, ResearchStatus::Unread);

        meta.transition(ResearchStatus::Reading);
        assert_eq!(meta.research_status, ResearchStatus::Reading);
        assert_eq!(meta.status_history.len(), 1);

        meta.transition(ResearchStatus::Processed);
        assert_eq!(meta.research_status, ResearchStatus::Processed);
        assert_eq!(meta.status_history.len(), 2);
    }

    #[test]
    fn test_source_metadata() {
        let source = SourceMetadata::new()
            .with_url("https://example.com")
            .with_authors(vec!["Author One".to_string(), "Author Two".to_string()])
            .with_confidence(4)
            .with_reliability(5);

        assert_eq!(source.url, Some("https://example.com".to_string()));
        assert_eq!(source.authors.len(), 2);
        assert_eq!(source.confidence, Some(4));
        assert_eq!(source.reliability, Some(5));
    }

    #[test]
    fn test_source_metadata_clamps_values() {
        let source = SourceMetadata::new()
            .with_confidence(10)
            .with_reliability(0);

        assert_eq!(source.confidence, Some(5)); // Clamped to max
        assert_eq!(source.reliability, Some(1)); // Clamped to min
    }

    #[test]
    fn test_parse_authors() {
        let authors = SourceMetadata::parse_authors("Alice, Bob, Charlie");
        assert_eq!(authors, vec!["Alice", "Bob", "Charlie"]);

        let authors = SourceMetadata::parse_authors("  Alice ,  Bob  ");
        assert_eq!(authors, vec!["Alice", "Bob"]);
    }

    #[test]
    fn test_analysis_structure() {
        let analysis = AnalysisStructure::new()
            .with_thesis("Main argument")
            .with_conclusion("Summary")
            .with_evidence(vec![
                EvidenceItem::new("[[^source1]]", "Claim 1").with_confidence(4),
                EvidenceItem::new("[[^source2]]", "Claim 2"),
            ]);

        assert_eq!(analysis.thesis, Some("Main argument".to_string()));
        assert_eq!(analysis.conclusion, Some("Summary".to_string()));
        assert_eq!(analysis.evidence.len(), 2);
        assert_eq!(analysis.evidence[0].confidence, Some(4));
    }

    #[test]
    fn test_archive() {
        let mut meta = ResearchMeta::new();
        assert!(!meta.archived);

        meta.archive();
        assert!(meta.archived);

        meta.unarchive();
        assert!(!meta.archived);
    }
}
