//! Zettelkasten quality validation
//!
//! Quality gates and warnings based on strict Zettelkasten principles
//! (Kadavy "Digital Zettelkasten" 2021, Ahrens "How to Take Smart Notes" 2017)

use serde::{Deserialize, Serialize};

/// Maximum word count before atomicity warning
pub const ATOMICITY_WORD_LIMIT: u32 = 300;

/// Days before a fleeting note is considered stale
pub const FLEETING_STALE_DAYS: u32 = 3;

/// Target range for links per permanent note
pub const MIN_LINKS_PER_PERMANENT: u32 = 1;
pub const IDEAL_LINKS_PER_PERMANENT: u32 = 3;

/// Quality warning produced during note operations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum QualityWarning {
    /// Permanent note has no outgoing links -- violates connectivity principle
    PermanentWithoutLinks,
    /// Literature note has no source URL or authors
    LiteratureWithoutSource,
    /// Note exceeds atomicity word limit
    NoteTooLong {
        word_count: u32,
        limit: u32,
    },
    /// Fleeting note has not been processed within threshold
    StaleFleetingNote {
        age_days: u32,
    },
    /// Note has no links in either direction (true orphan)
    OrphanNote,
    /// Note has incoming links but no outgoing (dead end)
    DeadEnd,
}

impl QualityWarning {
    /// Human-readable description of the warning
    pub fn message(&self) -> String {
        match self {
            QualityWarning::PermanentWithoutLinks => {
                "Permanent note has no outgoing links. Add [[connections]] to related notes.".to_string()
            }
            QualityWarning::LiteratureWithoutSource => {
                "Literature note has no source reference. Add --source-url or --source-authors.".to_string()
            }
            QualityWarning::NoteTooLong { word_count, limit } => {
                format!(
                    "Note has {} words (limit: {}). Consider splitting into atomic notes.",
                    word_count, limit
                )
            }
            QualityWarning::StaleFleetingNote { age_days } => {
                format!(
                    "Fleeting note is {} days old. Process into permanent/literature or discard.",
                    age_days
                )
            }
            QualityWarning::OrphanNote => {
                "Note has no links in either direction. Connect it to the knowledge graph.".to_string()
            }
            QualityWarning::DeadEnd => {
                "Note has incoming links but no outgoing. Add references to continue thought threads.".to_string()
            }
        }
    }

    /// Severity level for display
    pub fn severity(&self) -> WarningSeverity {
        match self {
            QualityWarning::PermanentWithoutLinks => WarningSeverity::Warning,
            QualityWarning::LiteratureWithoutSource => WarningSeverity::Warning,
            QualityWarning::NoteTooLong { .. } => WarningSeverity::Info,
            QualityWarning::StaleFleetingNote { .. } => WarningSeverity::Warning,
            QualityWarning::OrphanNote => WarningSeverity::Info,
            QualityWarning::DeadEnd => WarningSeverity::Info,
        }
    }
}

/// Warning severity level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningSeverity {
    Info,
    Warning,
}

impl WarningSeverity {
    pub fn as_str(&self) -> &'static str {
        match self {
            WarningSeverity::Info => "INFO",
            WarningSeverity::Warning => "WARNING",
        }
    }
}

/// Validate a note's word count against atomicity limit
pub fn check_atomicity(content: &str, limit: u32) -> Option<QualityWarning> {
    let word_count = content.split_whitespace().count() as u32;
    if word_count > limit {
        Some(QualityWarning::NoteTooLong { word_count, limit })
    } else {
        None
    }
}

/// Check if a fleeting note is stale
pub fn check_fleeting_staleness(
    created_at: &chrono::DateTime<chrono::Utc>,
    threshold_days: u32,
) -> Option<QualityWarning> {
    let age = chrono::Utc::now().signed_duration_since(*created_at);
    let age_days = age.num_days() as u32;
    if age_days >= threshold_days {
        Some(QualityWarning::StaleFleetingNote { age_days })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_atomicity_ok() {
        assert!(check_atomicity("short note", 300).is_none());
    }

    #[test]
    fn test_check_atomicity_too_long() {
        let long = "word ".repeat(301);
        let warning = check_atomicity(&long, 300);
        assert!(matches!(warning, Some(QualityWarning::NoteTooLong { .. })));
    }

    #[test]
    fn test_warning_messages() {
        let w = QualityWarning::PermanentWithoutLinks;
        assert!(w.message().contains("outgoing links"));

        let w = QualityWarning::StaleFleetingNote { age_days: 5 };
        assert!(w.message().contains("5 days"));
    }
}
