//! Template database operations

use rusqlite::{Connection, Row, params};
use serde::{Deserialize, Serialize};

use crate::error::StorageResult;

/// Template record from database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemplateRecord {
    pub id: String,
    pub name: String,
    pub content: String,
    pub content_hash: String,
    pub variables: Option<String>, // JSON array
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

const TPL_COLUMNS: &str =
    "id, name, content, content_hash, variables, description, created_at, updated_at";

impl TemplateRecord {
    fn from_row(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            name: row.get(1)?,
            content: row.get(2)?,
            content_hash: row.get(3)?,
            variables: row.get(4)?,
            description: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    }
}

/// Template database operations
pub struct Templates<'a> {
    conn: &'a Connection,
}

impl<'a> Templates<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self { conn }
    }

    /// Create a new template
    pub fn create(&self, record: &TemplateRecord) -> StorageResult<()> {
        self.conn.execute(
            &format!(
                "INSERT INTO templates ({}) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                TPL_COLUMNS
            ),
            params![
                record.id,
                record.name,
                record.content,
                record.content_hash,
                record.variables,
                record.description,
                record.created_at,
                record.updated_at,
            ],
        )?;
        Ok(())
    }

    /// Get a template by name
    pub fn get_by_name(&self, name: &str) -> StorageResult<Option<TemplateRecord>> {
        let sql = format!("SELECT {} FROM templates WHERE name = ?1", TPL_COLUMNS);
        let result = self
            .conn
            .query_row(&sql, params![name], TemplateRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// Get a template by ID
    pub fn get_by_id(&self, id: &str) -> StorageResult<Option<TemplateRecord>> {
        let sql = format!("SELECT {} FROM templates WHERE id = ?1", TPL_COLUMNS);
        let result = self
            .conn
            .query_row(&sql, params![id], TemplateRecord::from_row);

        match result {
            Ok(record) => Ok(Some(record)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    /// List all templates
    pub fn list(&self) -> StorageResult<Vec<TemplateRecord>> {
        let sql = format!("SELECT {} FROM templates ORDER BY name", TPL_COLUMNS);
        let mut stmt = self.conn.prepare(&sql)?;

        let rows = stmt.query_map([], TemplateRecord::from_row)?;

        let mut templates = Vec::new();
        for row in rows {
            templates.push(row?);
        }
        Ok(templates)
    }

    /// Update a template
    pub fn update(&self, record: &TemplateRecord) -> StorageResult<bool> {
        let rows = self.conn.execute(
            "UPDATE templates SET name = ?2, content = ?3, content_hash = ?4, variables = ?5, description = ?6, updated_at = ?7
             WHERE id = ?1",
            params![
                record.id,
                record.name,
                record.content,
                record.content_hash,
                record.variables,
                record.description,
                record.updated_at,
            ],
        )?;
        Ok(rows > 0)
    }

    /// Delete a template
    pub fn delete(&self, id: &str) -> StorageResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM templates WHERE id = ?1", params![id])?;
        Ok(rows > 0)
    }

    /// Delete a template by name
    pub fn delete_by_name(&self, name: &str) -> StorageResult<bool> {
        let rows = self
            .conn
            .execute("DELETE FROM templates WHERE name = ?1", params![name])?;
        Ok(rows > 0)
    }

    /// Get all content hashes (for garbage collection)
    pub fn all_content_hashes(&self) -> StorageResult<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT content_hash FROM templates")?;
        let rows = stmt.query_map([], |row| row.get(0))?;

        let mut hashes = Vec::new();
        for row in rows {
            hashes.push(row?);
        }
        Ok(hashes)
    }
}

/// Helper function to create Templates from Database
impl super::Database {
    pub fn templates(&self) -> Templates<'_> {
        Templates::new(self.conn())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;

    #[test]
    fn test_create_and_get() {
        let db = Database::in_memory().unwrap();
        let templates = db.templates();

        templates
            .create(&TemplateRecord {
                id: "tpl-1".to_string(),
                name: "daily".to_string(),
                content: "# {{title}}\n\nDate: {{date}}".to_string(),
                content_hash: "hash123".to_string(),
                variables: Some(r#"["title", "date"]"#.to_string()),
                description: Some("Daily note template".to_string()),
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        let tpl = templates.get_by_name("daily").unwrap();
        assert!(tpl.is_some());
        assert_eq!(
            tpl.unwrap().description,
            Some("Daily note template".to_string())
        );
    }

    #[test]
    fn test_list() {
        let db = Database::in_memory().unwrap();
        let templates = db.templates();

        for i in 1..=3 {
            templates
                .create(&TemplateRecord {
                    id: format!("tpl-{}", i),
                    name: format!("template-{}", i),
                    content: format!("Template content {}", i),
                    content_hash: format!("hash{}", i),
                    variables: None,
                    description: None,
                    created_at: "2024-01-01T00:00:00Z".to_string(),
                    updated_at: "2024-01-01T00:00:00Z".to_string(),
                })
                .unwrap();
        }

        let list = templates.list().unwrap();
        assert_eq!(list.len(), 3);
    }

    #[test]
    fn test_delete() {
        let db = Database::in_memory().unwrap();
        let templates = db.templates();

        templates
            .create(&TemplateRecord {
                id: "tpl-1".to_string(),
                name: "to-delete".to_string(),
                content: "delete me".to_string(),
                content_hash: "hash".to_string(),
                variables: None,
                description: None,
                created_at: "2024-01-01T00:00:00Z".to_string(),
                updated_at: "2024-01-01T00:00:00Z".to_string(),
            })
            .unwrap();

        assert!(templates.delete_by_name("to-delete").unwrap());
        assert!(templates.get_by_name("to-delete").unwrap().is_none());
    }
}
