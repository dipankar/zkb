//! Synthesis and discovery service
//!
//! The core agent-facing capability: finding novel connections, gaps,
//! communities, and providing multi-hop retrieval.

use std::collections::{HashMap, HashSet};

use zkb_core::metrics::{
    BridgeConnection, ClusterInfo, DanglingRef, NodeMetrics, NoteRef, RetrievalResult,
    RetrievedNote, StaleNote, Suggestion, SuggestionType, SynthesisAgenda, TagAnalysis,
    TagCooccurrence, WalkStep,
};
use zkb_storage::Vault;

use crate::error::SynthesisResult;
use crate::health::HealthService;

/// Service for knowledge synthesis and discovery
pub struct SynthesisService<'a> {
    vault: &'a Vault,
}

impl<'a> SynthesisService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    // === Discovery ===

    /// Find notes sharing N+ tags but not linked (semantic gap suggestions)
    pub fn find_semantic_gaps(&self, min_shared_tags: u32) -> SynthesisResult<Vec<Suggestion>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT
                n1.id, n1.slug, n1.title, n1.note_type,
                n2.id, n2.slug, n2.title, n2.note_type,
                COUNT(DISTINCT nt1.tag_id) as shared_tags
             FROM note_tags nt1
             INNER JOIN note_tags nt2 ON nt1.tag_id = nt2.tag_id
             INNER JOIN notes n1 ON nt1.note_id = n1.id
             INNER JOIN notes n2 ON nt2.note_id = n2.id
             LEFT JOIN links l ON (
                 (l.source_note_id = n1.id AND l.target_note_id = n2.id) OR
                 (l.source_note_id = n2.id AND l.target_note_id = n1.id)
             )
             WHERE nt1.note_id < nt2.note_id
               AND l.id IS NULL
             GROUP BY nt1.note_id, nt2.note_id
             HAVING COUNT(DISTINCT nt1.tag_id) >= ?1
             ORDER BY shared_tags DESC
             LIMIT 50",
        )?;

        let rows = stmt.query_map(rusqlite::params![min_shared_tags], |row| {
            let shared: u32 = row.get(8)?;
            Ok(Suggestion {
                id: None,
                source: NoteRef {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    title: row.get(2)?,
                    note_type: row.get(3)?,
                },
                target: NoteRef {
                    id: row.get(4)?,
                    slug: row.get(5)?,
                    title: row.get(6)?,
                    note_type: row.get(7)?,
                },
                suggestion_type: SuggestionType::SemanticGap,
                score: shared as f64,
                reason: format!("{} shared tags but no direct link", shared),
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Find A->B->C where A does not link to C (transitive closure opportunities)
    pub fn find_transitive_connections(&self) -> SynthesisResult<Vec<Suggestion>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT DISTINCT
                n1.id, n1.slug, n1.title, n1.note_type,
                n3.id, n3.slug, n3.title, n3.note_type,
                n2.title as via_title
             FROM links l1
             INNER JOIN links l2 ON l1.target_note_id = l2.source_note_id
             INNER JOIN notes n1 ON l1.source_note_id = n1.id
             INNER JOIN notes n2 ON l1.target_note_id = n2.id
             INNER JOIN notes n3 ON l2.target_note_id = n3.id
             LEFT JOIN links direct ON (
                 direct.source_note_id = n1.id AND direct.target_note_id = n3.id
             )
             WHERE n1.id != n3.id
               AND direct.id IS NULL
             LIMIT 50",
        )?;

        let rows = stmt.query_map([], |row| {
            let via: String = row.get(8)?;
            Ok(Suggestion {
                id: None,
                source: NoteRef {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    title: row.get(2)?,
                    note_type: row.get(3)?,
                },
                target: NoteRef {
                    id: row.get(4)?,
                    slug: row.get(5)?,
                    title: row.get(6)?,
                    note_type: row.get(7)?,
                },
                suggestion_type: SuggestionType::Transitive,
                score: 1.0,
                reason: format!("Connected via \"{}\"", via),
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Random walk from a starting note for serendipitous discovery
    pub fn random_walk(&self, start: Option<&str>, steps: u32) -> SynthesisResult<Vec<WalkStep>> {
        let conn = self.vault.db().conn();
        let mut path = Vec::new();

        // Pick start note
        let start_note: Option<(String, String, String, String)> = if let Some(id) = start {
            conn.query_row(
                "SELECT id, slug, title, note_type FROM notes WHERE slug = ?1 OR id = ?1",
                rusqlite::params![id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok()
        } else {
            conn.query_row(
                "SELECT id, slug, title, note_type FROM notes ORDER BY RANDOM() LIMIT 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .ok()
        };

        let Some((mut current_id, slug, title, note_type)) = start_note else {
            return Ok(path);
        };

        path.push(WalkStep {
            step: 0,
            note: NoteRef {
                id: current_id.clone(),
                slug,
                title,
                note_type,
            },
            link_type: None,
            was_random_restart: false,
        });

        for step in 1..=steps {
            // Try to follow a random outgoing link
            let next: Option<(String, String, String, String, String)> = conn
                .query_row(
                    "SELECT n.id, n.slug, n.title, n.note_type, l.link_type
                 FROM links l
                 INNER JOIN notes n ON l.target_note_id = n.id
                 WHERE l.source_note_id = ?1
                 ORDER BY RANDOM() LIMIT 1",
                    rusqlite::params![current_id],
                    |row| {
                        Ok((
                            row.get(0)?,
                            row.get(1)?,
                            row.get(2)?,
                            row.get(3)?,
                            row.get(4)?,
                        ))
                    },
                )
                .ok();

            if let Some((id, slug, title, note_type, link_type)) = next {
                current_id = id.clone();
                path.push(WalkStep {
                    step,
                    note: NoteRef {
                        id,
                        slug,
                        title,
                        note_type,
                    },
                    link_type: Some(link_type),
                    was_random_restart: false,
                });
            } else {
                // Random restart (with probability 1.0 since we have no outgoing links)
                let restart: Option<(String, String, String, String)> = conn
                    .query_row(
                        "SELECT id, slug, title, note_type FROM notes ORDER BY RANDOM() LIMIT 1",
                        [],
                        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                    )
                    .ok();

                if let Some((id, slug, title, note_type)) = restart {
                    current_id = id.clone();
                    path.push(WalkStep {
                        step,
                        note: NoteRef {
                            id,
                            slug,
                            title,
                            note_type,
                        },
                        link_type: None,
                        was_random_restart: true,
                    });
                } else {
                    break;
                }
            }
        }

        Ok(path)
    }

    /// Find dangling references (ideas to explore)
    pub fn find_exploration_opportunities(&self) -> SynthesisResult<Vec<DanglingRef>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT l.target_slug, COUNT(*) as ref_count,
                    GROUP_CONCAT(n.id || '|' || n.slug || '|' || n.title || '|' || n.note_type, ';;') as refs
             FROM links l
             INNER JOIN notes n ON l.source_note_id = n.id
             WHERE l.target_note_id IS NULL
             GROUP BY l.target_slug
             ORDER BY ref_count DESC"
        )?;

        let rows = stmt.query_map([], |row| {
            let target_slug: String = row.get(0)?;
            let ref_count: u32 = row.get(1)?;
            let refs_str: String = row.get(2)?;

            let referenced_by: Vec<NoteRef> = refs_str
                .split(";;")
                .filter_map(|s| {
                    let parts: Vec<&str> = s.splitn(4, '|').collect();
                    if parts.len() == 4 {
                        Some(NoteRef {
                            id: parts[0].to_string(),
                            slug: parts[1].to_string(),
                            title: parts[2].to_string(),
                            note_type: parts[3].to_string(),
                        })
                    } else {
                        None
                    }
                })
                .collect();

            Ok(DanglingRef {
                target_slug,
                referenced_by,
                reference_count: ref_count,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    // === Analysis ===

    /// Tag co-occurrence analysis
    pub fn analyze_tag_cooccurrence(&self) -> SynthesisResult<TagAnalysis> {
        let conn = self.vault.db().conn();

        // Co-occurrence matrix
        let mut stmt = conn.prepare(
            "SELECT t1.name, t2.name, COUNT(DISTINCT nt1.note_id) as cooccurrence
             FROM note_tags nt1
             INNER JOIN note_tags nt2 ON nt1.note_id = nt2.note_id
             INNER JOIN tags t1 ON nt1.tag_id = t1.id
             INNER JOIN tags t2 ON nt2.tag_id = t2.id
             WHERE t1.id < t2.id
             GROUP BY t1.id, t2.id
             ORDER BY cooccurrence DESC
             LIMIT 50",
        )?;

        let cooccurrences: Vec<TagCooccurrence> = stmt
            .query_map([], |row| {
                Ok(TagCooccurrence {
                    tag1: row.get(0)?,
                    tag2: row.get(1)?,
                    count: row.get(2)?,
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        let total_tags: u64 = conn.query_row("SELECT COUNT(*) FROM tags", [], |row| row.get(0))?;

        Ok(TagAnalysis {
            cooccurrences,
            surprising_absences: Vec::new(), // TODO: compute expected vs actual
            total_tags,
        })
    }

    /// Compute centrality metrics for all notes (PageRank + degree)
    pub fn compute_centrality(&self) -> SynthesisResult<Vec<NodeMetrics>> {
        let conn = self.vault.db().conn();

        // Get all notes
        let mut stmt = conn.prepare("SELECT id, slug, title FROM notes")?;
        let notes: Vec<(String, String, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?
            .filter_map(|r| r.ok())
            .collect();

        // Build adjacency
        let mut stmt = conn.prepare(
            "SELECT source_note_id, target_note_id FROM links WHERE target_note_id IS NOT NULL",
        )?;
        let edges: Vec<(String, String)> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        // Degree counts
        let mut in_degree: HashMap<String, u32> = HashMap::new();
        let mut out_degree: HashMap<String, u32> = HashMap::new();
        let mut outgoing: HashMap<String, Vec<String>> = HashMap::new();

        for (src, tgt) in &edges {
            *out_degree.entry(src.clone()).or_default() += 1;
            *in_degree.entry(tgt.clone()).or_default() += 1;
            outgoing.entry(src.clone()).or_default().push(tgt.clone());
        }

        // Simple PageRank (power iteration)
        let n = notes.len();
        if n == 0 {
            return Ok(Vec::new());
        }

        let damping = 0.85;
        let iterations = 20;
        let mut pagerank: HashMap<String, f64> = notes
            .iter()
            .map(|(id, _, _)| (id.clone(), 1.0 / n as f64))
            .collect();

        for _ in 0..iterations {
            let mut new_pr: HashMap<String, f64> = HashMap::new();
            let base = (1.0 - damping) / n as f64;

            for (id, _, _) in &notes {
                let mut rank = base;
                // Sum contributions from incoming links
                for (src, tgt) in &edges {
                    if tgt == id {
                        let src_out = *out_degree.get(src).unwrap_or(&1) as f64;
                        rank += damping * pagerank.get(src).unwrap_or(&0.0) / src_out;
                    }
                }
                new_pr.insert(id.clone(), rank);
            }
            pagerank = new_pr;
        }

        // Build metrics and store
        let now = chrono::Utc::now().to_rfc3339();
        let mut metrics = Vec::new();

        for (id, slug, title) in &notes {
            let m = NodeMetrics {
                note_id: id.clone(),
                slug: slug.clone(),
                title: title.clone(),
                degree_in: *in_degree.get(id).unwrap_or(&0),
                degree_out: *out_degree.get(id).unwrap_or(&0),
                betweenness: 0.0, // TODO: Brandes' algorithm
                pagerank: *pagerank.get(id).unwrap_or(&0.0),
                cluster_id: None,
            };

            // Store in node_metrics table
            conn.execute(
                "INSERT OR REPLACE INTO node_metrics (note_id, degree_in, degree_out, betweenness, pagerank, cluster_id, computed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![m.note_id, m.degree_in, m.degree_out, m.betweenness, m.pagerank, m.cluster_id, now],
            )?;

            metrics.push(m);
        }

        // Sort by PageRank descending
        metrics.sort_by(|a, b| {
            b.pagerank
                .partial_cmp(&a.pagerank)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(metrics)
    }

    // === Agent Retrieval ===

    /// Multi-hop context retrieval:
    /// 1. FTS5 search for initial candidates
    /// 2. Expand via link traversal (1-2 hops)
    /// 3. Return ordered context
    pub fn retrieve_context(
        &self,
        query: &str,
        max_notes: usize,
    ) -> SynthesisResult<RetrievalResult> {
        let conn = self.vault.db().conn();

        // Step 1: FTS search
        let mut stmt = conn.prepare(
            "SELECT n.id, n.slug, n.title, n.note_type, n.content,
                    rank
             FROM notes_fts fts
             INNER JOIN notes n ON fts.note_id = n.id
             WHERE notes_fts MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;

        let primary: Vec<RetrievedNote> = stmt
            .query_map(rusqlite::params![query, max_notes], |row| {
                let rank: f64 = row.get(5)?;
                Ok(RetrievedNote {
                    note: NoteRef {
                        id: row.get(0)?,
                        slug: row.get(1)?,
                        title: row.get(2)?,
                        note_type: row.get(3)?,
                    },
                    content: row.get(4)?,
                    retrieval_method: "fts".to_string(),
                    relevance: -rank, // FTS5 rank is negative (lower = better)
                })
            })?
            .filter_map(|r| r.ok())
            .collect();

        // Step 2: Expand via links (1 hop)
        let mut seen: HashSet<String> = primary.iter().map(|n| n.note.id.clone()).collect();
        let mut supporting = Vec::new();

        for pn in &primary {
            let mut stmt = conn.prepare(
                "SELECT n.id, n.slug, n.title, n.note_type, n.content, l.link_type
                 FROM links l
                 INNER JOIN notes n ON l.target_note_id = n.id
                 WHERE l.source_note_id = ?1 AND l.target_note_id IS NOT NULL
                 LIMIT 5",
            )?;

            let linked: Vec<RetrievedNote> = stmt
                .query_map(rusqlite::params![pn.note.id], |row| {
                    Ok(RetrievedNote {
                        note: NoteRef {
                            id: row.get(0)?,
                            slug: row.get(1)?,
                            title: row.get(2)?,
                            note_type: row.get(3)?,
                        },
                        content: row.get(4)?,
                        retrieval_method: "link_hop_1".to_string(),
                        relevance: pn.relevance * 0.5,
                    })
                })?
                .filter_map(|r| r.ok())
                .collect();

            for note in linked {
                if seen.insert(note.note.id.clone()) {
                    supporting.push(note);
                }
            }
        }

        let total = seen.len() as u64;

        Ok(RetrievalResult {
            primary,
            supporting,
            total_considered: total,
        })
    }

    /// Generate a full synthesis agenda for the agent
    pub fn generate_synthesis_agenda(&self) -> SynthesisResult<SynthesisAgenda> {
        let health = HealthService::new(self.vault);
        let score = health.health_score()?;
        let stale = health.stale_fleeting()?;

        let gaps = self.find_semantic_gaps(2)?;
        let transitive = self.find_transitive_connections()?;
        let exploration = self.find_exploration_opportunities()?;

        Ok(SynthesisAgenda {
            gaps,
            transitive,
            exploration_opportunities: exploration,
            stale_notes: stale,
            health_score: score,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use zkb_core::NoteType;
    use zkb_notes::crud::{CreateNoteRequest, NoteService};
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    #[test]
    fn test_empty_synthesis_agenda() {
        let (vault, _dir) = setup();
        let service = SynthesisService::new(&vault);

        let agenda = service.generate_synthesis_agenda().unwrap();
        assert_eq!(agenda.health_score, 100);
        assert!(agenda.gaps.is_empty());
        assert!(agenda.transitive.is_empty());
    }

    #[test]
    fn test_exploration_opportunities() {
        let (vault, _dir) = setup();
        let ns = NoteService::new(&vault);

        // Create a note with a dangling link
        ns.create(CreateNoteRequest {
            title: "Note With Dangling".to_string(),
            content: "Links to [[nonexistent-note]] here".to_string(),
            note_type: NoteType::Permanent,
            ..Default::default()
        })
        .unwrap();

        let service = SynthesisService::new(&vault);
        let opportunities = service.find_exploration_opportunities().unwrap();
        assert_eq!(opportunities.len(), 1);
        assert_eq!(opportunities[0].target_slug, "nonexistent-note");
        assert_eq!(opportunities[0].reference_count, 1);
    }

    #[test]
    fn test_random_walk_empty() {
        let (vault, _dir) = setup();
        let service = SynthesisService::new(&vault);

        let walk = service.random_walk(None, 5).unwrap();
        assert!(walk.is_empty());
    }

    #[test]
    fn test_compute_centrality() {
        let (vault, _dir) = setup();
        let ns = NoteService::new(&vault);

        ns.create(CreateNoteRequest {
            title: "Hub Note".to_string(),
            content: "Links to [[spoke1]] and [[spoke2]]".to_string(),
            note_type: NoteType::Structure,
            ..Default::default()
        })
        .unwrap();

        ns.create(CreateNoteRequest {
            title: "Spoke1".to_string(),
            content: "Content".to_string(),
            ..Default::default()
        })
        .unwrap();

        ns.create(CreateNoteRequest {
            title: "Spoke2".to_string(),
            content: "Content".to_string(),
            ..Default::default()
        })
        .unwrap();

        let service = SynthesisService::new(&vault);
        let metrics = service.compute_centrality().unwrap();
        assert_eq!(metrics.len(), 3);

        // Hub note should have highest out-degree
        let hub = metrics.iter().find(|m| m.slug == "hub-note").unwrap();
        assert_eq!(hub.degree_out, 2);
    }

    #[test]
    fn test_retrieve_context() {
        let (vault, _dir) = setup();
        let ns = NoteService::new(&vault);

        ns.create(CreateNoteRequest {
            title: "Rust Programming".to_string(),
            content: "Rust is a systems programming language focused on safety".to_string(),
            tags: vec!["rust".to_string(), "programming".to_string()],
            ..Default::default()
        })
        .unwrap();

        let service = SynthesisService::new(&vault);
        let result = service.retrieve_context("rust programming", 10).unwrap();
        assert!(!result.primary.is_empty());
        assert_eq!(result.primary[0].note.slug, "rust-programming");
    }
}
