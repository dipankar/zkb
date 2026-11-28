//! Knowledge base quality measurement
//!
//! Health score, quality metrics, and Zettelkasten principle validation.

use zkb_core::{
    metrics::{AtomicityViolation, ConnectivityStats, HealthReport, NoteRef, StaleNote},
    quality::{self, QualityWarning},
};
use zkb_storage::Vault;

use crate::error::SynthesisResult;

/// Service for measuring knowledge base quality
pub struct HealthService<'a> {
    vault: &'a Vault,
}

impl<'a> HealthService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Full health report with all quality metrics
    pub fn check_all(&self) -> SynthesisResult<HealthReport> {
        let stale = self.stale_fleeting()?;
        let unlinked = self.unlinked_permanent()?;
        let orphans = self.orphans()?;
        let no_source = self.sourceless_literature()?;
        let atomicity = self.atomicity_violations()?;
        let dead_ends = self.dead_ends()?;
        let connectivity = self.connectivity_stats()?;

        let mut warnings = Vec::new();
        for s in &stale {
            warnings.push(QualityWarning::StaleFleetingNote {
                age_days: s.age_days,
            });
        }
        for _ in &unlinked {
            warnings.push(QualityWarning::PermanentWithoutLinks);
        }
        for _ in &orphans {
            warnings.push(QualityWarning::OrphanNote);
        }
        for _ in &no_source {
            warnings.push(QualityWarning::LiteratureWithoutSource);
        }

        let score = self.compute_health_score(
            &connectivity,
            &stale,
            &unlinked,
            &orphans,
            &no_source,
            &atomicity,
        );

        Ok(HealthReport {
            score,
            stale_fleeting: stale,
            unlinked_permanent: unlinked,
            orphans,
            literature_without_source: no_source,
            atomicity_violations: atomicity,
            dead_ends,
            connectivity,
            warnings,
        })
    }

    /// Stale fleeting notes (older than config threshold)
    pub fn stale_fleeting(&self) -> SynthesisResult<Vec<StaleNote>> {
        let threshold = self.vault.config().fleeting_stale_days as i64;
        let conn = self.vault.db().conn();

        let mut stmt = conn.prepare(
            "SELECT id, slug, title, note_type,
                    CAST(julianday('now') - julianday(created_at) AS INTEGER) as age_days
             FROM notes
             WHERE note_type = 'fleeting'
               AND CAST(julianday('now') - julianday(created_at) AS INTEGER) >= ?1
             ORDER BY created_at ASC",
        )?;

        let rows = stmt.query_map(rusqlite::params![threshold], |row| {
            Ok((
                NoteRef {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    title: row.get(2)?,
                    note_type: row.get(3)?,
                },
                row.get::<_, i64>(4)? as u32,
            ))
        })?;

        let mut result = Vec::new();
        for row in rows {
            let (note, age_days) = row?;
            result.push(StaleNote { note, age_days });
        }
        Ok(result)
    }

    /// Permanent notes with zero outgoing links
    pub fn unlinked_permanent(&self) -> SynthesisResult<Vec<NoteRef>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT n.id, n.slug, n.title, n.note_type
             FROM notes n
             LEFT JOIN links l ON n.id = l.source_note_id
             WHERE n.note_type = 'permanent'
               AND l.id IS NULL",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(NoteRef {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                note_type: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Literature notes without source metadata
    pub fn sourceless_literature(&self) -> SynthesisResult<Vec<NoteRef>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT id, slug, title, note_type
             FROM notes
             WHERE note_type = 'literature'
               AND (source_url IS NULL OR source_url = '')
               AND (source_authors IS NULL OR source_authors = '' OR source_authors = '[]')",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(NoteRef {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                note_type: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// True orphans: zero incoming AND outgoing links
    pub fn orphans(&self) -> SynthesisResult<Vec<NoteRef>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT n.id, n.slug, n.title, n.note_type
             FROM notes n
             LEFT JOIN links l1 ON n.id = l1.source_note_id
             LEFT JOIN links l2 ON n.id = l2.target_note_id
             WHERE l1.id IS NULL AND l2.id IS NULL",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(NoteRef {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                note_type: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Dead ends: incoming links but no outgoing
    pub fn dead_ends(&self) -> SynthesisResult<Vec<NoteRef>> {
        let conn = self.vault.db().conn();
        let mut stmt = conn.prepare(
            "SELECT n.id, n.slug, n.title, n.note_type
             FROM notes n
             INNER JOIN links l2 ON n.id = l2.target_note_id
             LEFT JOIN links l1 ON n.id = l1.source_note_id
             WHERE l1.id IS NULL
             GROUP BY n.id",
        )?;

        let rows = stmt.query_map([], |row| {
            Ok(NoteRef {
                id: row.get(0)?,
                slug: row.get(1)?,
                title: row.get(2)?,
                note_type: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Notes exceeding atomicity word limit
    pub fn atomicity_violations(&self) -> SynthesisResult<Vec<AtomicityViolation>> {
        let limit = self.vault.config().atomicity_word_limit;
        let conn = self.vault.db().conn();

        // SQLite word count approximation via length difference
        let mut stmt = conn.prepare("SELECT id, slug, title, note_type, content FROM notes")?;

        let rows = stmt.query_map([], |row| {
            let content: String = row.get(4)?;
            Ok((
                NoteRef {
                    id: row.get(0)?,
                    slug: row.get(1)?,
                    title: row.get(2)?,
                    note_type: row.get(3)?,
                },
                content,
            ))
        })?;

        let mut violations = Vec::new();
        for row in rows {
            let (note, content) = row?;
            let word_count = content.split_whitespace().count() as u32;
            if word_count > limit {
                violations.push(AtomicityViolation {
                    note,
                    word_count,
                    limit,
                });
            }
        }
        Ok(violations)
    }

    /// Connectivity statistics
    pub fn connectivity_stats(&self) -> SynthesisResult<ConnectivityStats> {
        let conn = self.vault.db().conn();

        let total_notes: u64 =
            conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;

        let total_links: u64 =
            conn.query_row("SELECT COUNT(*) FROM links", [], |row| row.get(0))?;

        // Notes by type
        let mut stmt = conn.prepare("SELECT note_type, COUNT(*) FROM notes GROUP BY note_type")?;
        let notes_by_type: std::collections::HashMap<String, u64> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        // Links by type
        let mut stmt = conn.prepare("SELECT link_type, COUNT(*) FROM links GROUP BY link_type")?;
        let links_by_type: std::collections::HashMap<String, u64> = stmt
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        let avg_links = if total_notes > 0 {
            total_links as f64 / total_notes as f64
        } else {
            0.0
        };

        // Connectivity ratio: % of notes reachable from structure notes (via recursive CTE)
        let connectivity_ratio = self.compute_connectivity_ratio(conn)?;

        Ok(ConnectivityStats {
            total_notes,
            total_links,
            notes_by_type,
            links_by_type,
            avg_links_per_note: avg_links,
            connectivity_ratio,
            avg_clustering_coeff: 0.0, // computed by synthesis service
        })
    }

    /// Overall health score (0-100)
    pub fn health_score(&self) -> SynthesisResult<u32> {
        let report = self.check_all()?;
        Ok(report.score)
    }

    /// Compute connectivity ratio via recursive CTE
    fn compute_connectivity_ratio(&self, conn: &rusqlite::Connection) -> SynthesisResult<f64> {
        let total: u64 = conn.query_row("SELECT COUNT(*) FROM notes", [], |row| row.get(0))?;

        if total == 0 {
            return Ok(1.0);
        }

        // BFS from all structure notes
        let reachable: u64 = conn.query_row(
            "WITH RECURSIVE reachable(id) AS (
                SELECT id FROM notes WHERE note_type = 'structure'
                UNION
                SELECT l.target_note_id
                FROM links l
                INNER JOIN reachable r ON l.source_note_id = r.id
                WHERE l.target_note_id IS NOT NULL
                UNION
                SELECT l.source_note_id
                FROM links l
                INNER JOIN reachable r ON l.target_note_id = r.id
            )
            SELECT COUNT(DISTINCT id) FROM reachable",
            [],
            |row| row.get(0),
        )?;

        Ok(reachable as f64 / total as f64)
    }

    /// Compute weighted health score
    fn compute_health_score(
        &self,
        connectivity: &ConnectivityStats,
        stale: &[StaleNote],
        unlinked: &[NoteRef],
        orphans: &[NoteRef],
        no_source: &[NoteRef],
        atomicity: &[AtomicityViolation],
    ) -> u32 {
        let total = connectivity.total_notes;
        if total == 0 {
            return 100;
        }

        // 30% connectivity ratio
        let connectivity_score = (connectivity.connectivity_ratio * 100.0 * 0.3) as f64;

        // 20% link density (target 3-5 links per note)
        let density_ratio = (connectivity.avg_links_per_note / 3.0).min(1.0);
        let density_score = density_ratio * 100.0 * 0.2;

        // 15% no orphans
        let orphan_ratio = 1.0 - (orphans.len() as f64 / total as f64).min(1.0);
        let orphan_score = orphan_ratio * 100.0 * 0.15;

        // 15% processing discipline (fleeting notes processed)
        let fleeting_count = *connectivity.notes_by_type.get("fleeting").unwrap_or(&0);
        let stale_ratio = if fleeting_count > 0 {
            1.0 - (stale.len() as f64 / fleeting_count as f64).min(1.0)
        } else {
            1.0
        };
        let processing_score = stale_ratio * 100.0 * 0.15;

        // 10% source coverage
        let lit_count = *connectivity.notes_by_type.get("literature").unwrap_or(&0);
        let source_ratio = if lit_count > 0 {
            1.0 - (no_source.len() as f64 / lit_count as f64).min(1.0)
        } else {
            1.0
        };
        let source_score = source_ratio * 100.0 * 0.10;

        // 10% atomicity compliance
        let atomicity_ratio = 1.0 - (atomicity.len() as f64 / total as f64).min(1.0);
        let atomicity_score = atomicity_ratio * 100.0 * 0.10;

        let total_score = connectivity_score
            + density_score
            + orphan_score
            + processing_score
            + source_score
            + atomicity_score;

        (total_score as u32).min(100)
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
    fn test_empty_vault_health() {
        let (vault, _dir) = setup();
        let service = HealthService::new(&vault);

        let report = service.check_all().unwrap();
        assert_eq!(report.score, 100);
        assert!(report.orphans.is_empty());
    }

    #[test]
    fn test_orphan_detection() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "Orphan Note".to_string(),
                content: "No links here".to_string(),
                note_type: NoteType::Permanent,
                ..Default::default()
            })
            .unwrap();

        let health = HealthService::new(&vault);
        let orphans = health.orphans().unwrap();
        assert_eq!(orphans.len(), 1);
        assert_eq!(orphans[0].slug, "orphan-note");
    }

    #[test]
    fn test_unlinked_permanent() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "No Outgoing".to_string(),
                content: "Just text, no links".to_string(),
                note_type: NoteType::Permanent,
                ..Default::default()
            })
            .unwrap();

        let health = HealthService::new(&vault);
        let unlinked = health.unlinked_permanent().unwrap();
        assert_eq!(unlinked.len(), 1);
    }

    #[test]
    fn test_sourceless_literature() {
        let (vault, _dir) = setup();
        let note_service = NoteService::new(&vault);

        note_service
            .create(CreateNoteRequest {
                title: "No Source".to_string(),
                content: "Literature note without source".to_string(),
                note_type: NoteType::Literature,
                ..Default::default()
            })
            .unwrap();

        let health = HealthService::new(&vault);
        let no_source = health.sourceless_literature().unwrap();
        assert_eq!(no_source.len(), 1);
    }
}
