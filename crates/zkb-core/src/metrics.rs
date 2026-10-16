//! Graph analytics and quality metric types
//!
//! Types for health reports, node metrics, suggestions, cluster info,
//! and synthesis results used by the health and synthesis services.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::quality::QualityWarning;

/// Reference to a note (lightweight, for listing)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoteRef {
    pub id: String,
    pub slug: String,
    pub title: String,
    pub note_type: String,
}

/// A stale fleeting note with age info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StaleNote {
    pub note: NoteRef,
    pub age_days: u32,
}

/// Atomicity violation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AtomicityViolation {
    pub note: NoteRef,
    pub word_count: u32,
    pub limit: u32,
}

/// Full health report for the knowledge base
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthReport {
    /// Overall health score (0-100)
    pub score: u32,
    /// Fleeting notes past staleness threshold
    pub stale_fleeting: Vec<StaleNote>,
    /// Permanent notes with zero outgoing links
    pub unlinked_permanent: Vec<NoteRef>,
    /// Notes with no links in either direction
    pub orphans: Vec<NoteRef>,
    /// Literature notes without source metadata
    pub literature_without_source: Vec<NoteRef>,
    /// Notes exceeding atomicity word limit
    pub atomicity_violations: Vec<AtomicityViolation>,
    /// Dead ends (incoming but no outgoing)
    pub dead_ends: Vec<NoteRef>,
    /// Aggregate connectivity statistics
    pub connectivity: ConnectivityStats,
    /// All quality warnings
    pub warnings: Vec<QualityWarning>,
}

/// Aggregate connectivity statistics for the knowledge base
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ConnectivityStats {
    pub total_notes: u64,
    pub total_links: u64,
    pub notes_by_type: HashMap<String, u64>,
    pub links_by_type: HashMap<String, u64>,
    /// Average outgoing links per note
    pub avg_links_per_note: f64,
    /// Percentage of notes reachable from structure notes
    pub connectivity_ratio: f64,
    /// Average local clustering coefficient
    pub avg_clustering_coeff: f64,
}

/// Precomputed graph metrics for a single note
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeMetrics {
    pub note_id: String,
    pub slug: String,
    pub title: String,
    pub degree_in: u32,
    pub degree_out: u32,
    pub betweenness: f64,
    pub pagerank: f64,
    pub cluster_id: Option<u32>,
}

/// Type of connection suggestion
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SuggestionType {
    /// Notes sharing tags but not linked
    SemanticGap,
    /// A->B->C exists but not A->C
    Transitive,
    /// Cross-cluster link opportunity
    WeakLink,
}

impl SuggestionType {
    pub fn as_str(&self) -> &'static str {
        match self {
            SuggestionType::SemanticGap => "semantic_gap",
            SuggestionType::Transitive => "transitive",
            SuggestionType::WeakLink => "weak_link",
        }
    }
}

impl std::str::FromStr for SuggestionType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "semantic_gap" => Ok(SuggestionType::SemanticGap),
            "transitive" => Ok(SuggestionType::Transitive),
            "weak_link" => Ok(SuggestionType::WeakLink),
            _ => Err(format!("Unknown suggestion type: {}", s)),
        }
    }
}

/// A suggested connection between two notes
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: Option<i64>,
    pub source: NoteRef,
    pub target: NoteRef,
    pub suggestion_type: SuggestionType,
    pub score: f64,
    pub reason: String,
}

/// Cluster/community info from community detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClusterInfo {
    pub cluster_id: u32,
    pub note_count: u32,
    pub notes: Vec<NoteRef>,
    pub top_tags: Vec<String>,
    pub avg_staleness_days: f64,
    pub cross_cluster_links: u32,
}

/// Tag co-occurrence entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagCooccurrence {
    pub tag1: String,
    pub tag2: String,
    pub count: u32,
}

/// Tag analysis results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TagAnalysis {
    /// Top co-occurring tag pairs
    pub cooccurrences: Vec<TagCooccurrence>,
    /// Tags that appear in many notes but rarely together (surprising absences)
    pub surprising_absences: Vec<TagCooccurrence>,
    /// Total unique tags
    pub total_tags: u64,
}

/// Growth analysis over time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthAnalysis {
    pub entries: Vec<GrowthEntry>,
}

/// Growth entry for a time period
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrowthEntry {
    pub period: String,
    pub notes_created: u64,
    pub links_created: u64,
    pub notes_by_type: HashMap<String, u64>,
}

/// A step in a random walk exploration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WalkStep {
    pub step: u32,
    pub note: NoteRef,
    pub link_type: Option<String>,
    pub was_random_restart: bool,
}

/// Result of multi-hop context retrieval
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievalResult {
    /// Primary matching notes (direct FTS hits)
    pub primary: Vec<RetrievedNote>,
    /// Supporting notes found via link expansion
    pub supporting: Vec<RetrievedNote>,
    /// Total notes considered
    pub total_considered: u64,
}

/// A note retrieved with relevance info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetrievedNote {
    pub note: NoteRef,
    pub content: String,
    /// How this note was found (fts, link_hop_1, link_hop_2, etc.)
    pub retrieval_method: String,
    /// Relevance score (higher = more relevant)
    pub relevance: f64,
}

/// Dangling reference -- a link to a note that doesn't exist yet
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DanglingRef {
    pub target_slug: String,
    pub referenced_by: Vec<NoteRef>,
    pub reference_count: u32,
}

/// Cross-cluster bridge connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BridgeConnection {
    pub source: NoteRef,
    pub target: NoteRef,
    pub source_cluster: u32,
    pub target_cluster: u32,
    pub link_type: String,
}

/// Full synthesis agenda for an agent
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SynthesisAgenda {
    /// Semantic gaps to potentially connect
    pub gaps: Vec<Suggestion>,
    /// Transitive connections to consider
    pub transitive: Vec<Suggestion>,
    /// Dangling references that could become notes
    pub exploration_opportunities: Vec<DanglingRef>,
    /// Stale fleeting notes needing processing
    pub stale_notes: Vec<StaleNote>,
    /// Health score at time of generation
    pub health_score: u32,
}

/// Staleness entry for reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StalenessEntry {
    pub note_type: String,
    pub count: u64,
    pub avg_days_since_update: f64,
}
