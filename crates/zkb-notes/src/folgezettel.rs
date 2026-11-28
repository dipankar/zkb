//! Folgezettel addressing service
//!
//! Manages Luhmann-style branching IDs for thought threads.

use zkb_core::metrics::NoteRef;
use zkb_storage::Vault;

use crate::error::NotesResult;

/// Service for Folgezettel addressing
pub struct FolgezettelService<'a> {
    vault: &'a Vault,
}

impl<'a> FolgezettelService<'a> {
    pub fn new(vault: &'a Vault) -> Self {
        Self { vault }
    }

    /// Assign next available root-level Folgezettel ID ("1", "2", "3", ...)
    pub fn assign_root(&self) -> NotesResult<String> {
        let conn = self.vault.db().conn();
        let max: Option<String> = conn
            .query_row(
                "SELECT folgezettel_id FROM notes
             WHERE folgezettel_id IS NOT NULL
               AND folgezettel_id GLOB '[0-9]*'
               AND length(folgezettel_id) = length(CAST(CAST(folgezettel_id AS INTEGER) AS TEXT))
             ORDER BY CAST(folgezettel_id AS INTEGER) DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .ok();

        let next = match max {
            Some(s) => {
                let n: u32 = s.parse().unwrap_or(0);
                (n + 1).to_string()
            }
            None => "1".to_string(),
        };

        Ok(next)
    }

    /// Assign next child ID under a parent Folgezettel
    /// e.g., parent "1" -> "1a", "1b", etc.
    /// e.g., parent "1a" -> "1a1", "1a2", etc.
    pub fn assign_child(&self, parent: &str) -> NotesResult<String> {
        let conn = self.vault.db().conn();

        // Determine if next segment should be letter or number
        let last_char = parent.chars().last().unwrap_or('0');
        let is_digit = last_char.is_ascii_digit();

        if is_digit {
            // Next segment is a letter: find max letter child
            let pattern = format!("{}[a-z]", parent);
            let max: Option<String> = conn
                .query_row(
                    "SELECT folgezettel_id FROM notes
                 WHERE folgezettel_id IS NOT NULL
                   AND folgezettel_id GLOB ?1
                   AND length(folgezettel_id) = ?2
                 ORDER BY folgezettel_id DESC LIMIT 1",
                    rusqlite::params![pattern, parent.len() + 1],
                    |row| row.get(0),
                )
                .ok();

            let next_letter = match max {
                Some(s) => {
                    let last = s.chars().last().unwrap_or('`');
                    let next = (last as u8 + 1) as char;
                    if next > 'z' {
                        return Err(crate::error::NotesError::InvalidInput(
                            "Exceeded maximum branches (a-z)".to_string(),
                        ));
                    }
                    next
                }
                None => 'a',
            };

            Ok(format!("{}{}", parent, next_letter))
        } else {
            // Next segment is a number: find max number child
            let pattern = format!("{}[0-9]*", parent);
            let children: Vec<String> = {
                let mut stmt = conn.prepare(
                    "SELECT folgezettel_id FROM notes
                     WHERE folgezettel_id IS NOT NULL
                       AND folgezettel_id GLOB ?1
                       AND length(folgezettel_id) > ?2",
                )?;
                stmt.query_map(rusqlite::params![pattern, parent.len()], |row| row.get(0))?
                    .filter_map(|r| r.ok())
                    .collect()
            };

            // Find max direct child number
            let mut max_num = 0u32;
            for child in &children {
                let suffix = &child[parent.len()..];
                // Get the leading digits
                let num_str: String = suffix.chars().take_while(|c| c.is_ascii_digit()).collect();
                if let Ok(n) = num_str.parse::<u32>() {
                    if n > max_num {
                        max_num = n;
                    }
                }
            }

            Ok(format!("{}{}", parent, max_num + 1))
        }
    }

    /// Get all notes in a Folgezettel thread (prefix match)
    pub fn get_thread(&self, prefix: &str) -> NotesResult<Vec<(String, NoteRef)>> {
        let conn = self.vault.db().conn();
        let pattern = format!("{}*", prefix);

        let mut stmt = conn.prepare(
            "SELECT folgezettel_id, id, slug, title, note_type
             FROM notes
             WHERE folgezettel_id IS NOT NULL
               AND folgezettel_id GLOB ?1
             ORDER BY folgezettel_id ASC",
        )?;

        let rows = stmt.query_map(rusqlite::params![pattern], |row| {
            Ok((
                row.get::<_, String>(0)?,
                NoteRef {
                    id: row.get(1)?,
                    slug: row.get(2)?,
                    title: row.get(3)?,
                    note_type: row.get(4)?,
                },
            ))
        })?;

        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    /// Assign a Folgezettel ID to a note
    pub fn assign(&self, note_id: &str, fz_id: &str) -> NotesResult<()> {
        let conn = self.vault.db().conn();
        conn.execute(
            "UPDATE notes SET folgezettel_id = ?1 WHERE id = ?2",
            rusqlite::params![fz_id, note_id],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crud::{CreateNoteRequest, NoteService};
    use tempfile::TempDir;
    use zkb_core::NoteType;
    use zkb_storage::VaultConfig;

    fn setup() -> (Vault, TempDir) {
        let dir = TempDir::new().unwrap();
        let vault = Vault::init(dir.path(), VaultConfig::default()).unwrap();
        (vault, dir)
    }

    #[test]
    fn test_assign_root() {
        let (vault, _dir) = setup();
        let fz = FolgezettelService::new(&vault);

        assert_eq!(fz.assign_root().unwrap(), "1");

        // Create a note with fz_id "1"
        let ns = NoteService::new(&vault);
        let note = ns
            .create(CreateNoteRequest {
                title: "First".to_string(),
                content: "Content".to_string(),
                ..Default::default()
            })
            .unwrap();
        fz.assign(&note.note.meta.id.to_string(), "1").unwrap();

        assert_eq!(fz.assign_root().unwrap(), "2");
    }

    #[test]
    fn test_assign_child_letter() {
        let (vault, _dir) = setup();
        let fz = FolgezettelService::new(&vault);
        let ns = NoteService::new(&vault);

        // Create root note
        let n1 = ns
            .create(CreateNoteRequest {
                title: "Root".to_string(),
                content: "Content".to_string(),
                ..Default::default()
            })
            .unwrap();
        fz.assign(&n1.note.meta.id.to_string(), "1").unwrap();

        // First child of "1" should be "1a"
        assert_eq!(fz.assign_child("1").unwrap(), "1a");

        // Create "1a"
        let n2 = ns
            .create(CreateNoteRequest {
                title: "Branch A".to_string(),
                content: "Content".to_string(),
                ..Default::default()
            })
            .unwrap();
        fz.assign(&n2.note.meta.id.to_string(), "1a").unwrap();

        // Next child of "1" should be "1b"
        assert_eq!(fz.assign_child("1").unwrap(), "1b");
    }

    #[test]
    fn test_get_thread() {
        let (vault, _dir) = setup();
        let fz = FolgezettelService::new(&vault);
        let ns = NoteService::new(&vault);

        for (title, fz_id) in [("Root", "1"), ("Branch", "1a"), ("Deeper", "1a1")] {
            let n = ns
                .create(CreateNoteRequest {
                    title: title.to_string(),
                    content: "Content".to_string(),
                    ..Default::default()
                })
                .unwrap();
            fz.assign(&n.note.meta.id.to_string(), fz_id).unwrap();
        }

        let thread = fz.get_thread("1").unwrap();
        assert_eq!(thread.len(), 3);
        assert_eq!(thread[0].0, "1");
        assert_eq!(thread[1].0, "1a");
        assert_eq!(thread[2].0, "1a1");
    }
}
