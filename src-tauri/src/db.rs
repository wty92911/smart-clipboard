use std::path::Path;

use rusqlite::{params, Connection};

use crate::error::AppError;
use crate::models::{ClipboardItem, ContentType};

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(app_data_dir: &Path) -> Result<Self, AppError> {
        let db_dir = app_data_dir.join("ghost-clip");
        std::fs::create_dir_all(&db_dir)?;
        let db_path = db_dir.join("ghost-clip.db");

        let conn = Connection::open(db_path)?;

        conn.execute_batch("PRAGMA journal_mode=WAL;")?;
        conn.execute_batch("PRAGMA foreign_keys=ON;")?;

        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS clipboard_items (
                id TEXT PRIMARY KEY,
                content_type TEXT NOT NULL,
                content_text TEXT,
                content_hash TEXT NOT NULL UNIQUE,
                image_path TEXT,
                is_pinned INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_clipboard_items_created_at
                ON clipboard_items(created_at);

            CREATE VIRTUAL TABLE IF NOT EXISTS clipboard_fts USING fts5(
                content_text,
                content=clipboard_items,
                content_rowid=rowid
            );

            CREATE TRIGGER IF NOT EXISTS clipboard_fts_insert AFTER INSERT ON clipboard_items BEGIN
                INSERT INTO clipboard_fts(rowid, content_text)
                VALUES (new.rowid, new.content_text);
            END;

            CREATE TRIGGER IF NOT EXISTS clipboard_fts_delete AFTER DELETE ON clipboard_items BEGIN
                INSERT INTO clipboard_fts(clipboard_fts, rowid, content_text)
                VALUES ('delete', old.rowid, old.content_text);
            END;

            CREATE TRIGGER IF NOT EXISTS clipboard_fts_update AFTER UPDATE ON clipboard_items BEGIN
                INSERT INTO clipboard_fts(clipboard_fts, rowid, content_text)
                VALUES ('delete', old.rowid, old.content_text);
                INSERT INTO clipboard_fts(rowid, content_text)
                VALUES (new.rowid, new.content_text);
            END;",
        )?;

        Ok(Self { conn })
    }

    pub fn insert_item(&self, item: &ClipboardItem) -> Result<(), AppError> {
        self.conn.execute(
            "INSERT OR IGNORE INTO clipboard_items
                (id, content_type, content_text, content_hash, image_path, is_pinned, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                item.id,
                item.content_type.to_string(),
                item.content_text,
                item.content_hash,
                item.image_path,
                item.is_pinned as i32,
                item.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn get_items(&self, limit: u32, offset: u32) -> Result<Vec<ClipboardItem>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, content_type, content_text, content_hash, image_path, is_pinned, created_at
             FROM clipboard_items
             ORDER BY is_pinned DESC, created_at DESC
             LIMIT ?1 OFFSET ?2",
        )?;

        let items = stmt
            .query_map(params![limit, offset], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ContentType::from(row.get::<_, String>(1)?.as_str()),
                    content_text: row.get(2)?,
                    content_hash: row.get(3)?,
                    image_path: row.get(4)?,
                    is_pinned: row.get::<_, i32>(5)? != 0,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }

    pub fn search_items(&self, query: &str) -> Result<Vec<ClipboardItem>, AppError> {
        let fts_query = query
            .split_whitespace()
            .map(|term| format!("\"{}\"", term.replace('"', "\"\"")))
            .collect::<Vec<_>>()
            .join(" ");

        let mut stmt = self.conn.prepare(
            "SELECT ci.id, ci.content_type, ci.content_text, ci.content_hash,
                    ci.image_path, ci.is_pinned, ci.created_at
             FROM clipboard_items ci
             JOIN clipboard_fts fts ON ci.rowid = fts.rowid
             WHERE clipboard_fts MATCH ?1
             ORDER BY ci.is_pinned DESC, ci.created_at DESC
             LIMIT 50",
        )?;

        let items = stmt
            .query_map(params![fts_query], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ContentType::from(row.get::<_, String>(1)?.as_str()),
                    content_text: row.get(2)?,
                    content_hash: row.get(3)?,
                    image_path: row.get(4)?,
                    is_pinned: row.get::<_, i32>(5)? != 0,
                    created_at: row.get(6)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(items)
    }

    pub fn delete_item(&self, id: &str) -> Result<Option<String>, AppError> {
        let image_path: Option<String> = self
            .conn
            .query_row(
                "SELECT image_path FROM clipboard_items WHERE id = ?1",
                params![id],
                |row| row.get(0),
            )
            .ok();

        self.conn
            .execute("DELETE FROM clipboard_items WHERE id = ?1", params![id])?;

        Ok(image_path)
    }

    pub fn toggle_pin(&self, id: &str) -> Result<bool, AppError> {
        self.conn.execute(
            "UPDATE clipboard_items SET is_pinned = CASE WHEN is_pinned = 0 THEN 1 ELSE 0 END WHERE id = ?1",
            params![id],
        )?;

        let is_pinned: bool = self.conn.query_row(
            "SELECT is_pinned FROM clipboard_items WHERE id = ?1",
            params![id],
            |row| row.get::<_, i32>(0).map(|v| v != 0),
        )?;

        Ok(is_pinned)
    }

    pub fn get_item_by_id(&self, id: &str) -> Result<Option<ClipboardItem>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, content_type, content_text, content_hash, image_path, is_pinned, created_at
             FROM clipboard_items
             WHERE id = ?1",
        )?;

        let item = stmt
            .query_row(params![id], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ContentType::from(row.get::<_, String>(1)?.as_str()),
                    content_text: row.get(2)?,
                    content_hash: row.get(3)?,
                    image_path: row.get(4)?,
                    is_pinned: row.get::<_, i32>(5)? != 0,
                    created_at: row.get(6)?,
                })
            })
            .ok();

        Ok(item)
    }

    pub fn get_item_by_hash(&self, hash: &str) -> Result<Option<ClipboardItem>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, content_type, content_text, content_hash, image_path, is_pinned, created_at
             FROM clipboard_items
             WHERE content_hash = ?1",
        )?;

        let item = stmt
            .query_row(params![hash], |row| {
                Ok(ClipboardItem {
                    id: row.get(0)?,
                    content_type: ContentType::from(row.get::<_, String>(1)?.as_str()),
                    content_text: row.get(2)?,
                    content_hash: row.get(3)?,
                    image_path: row.get(4)?,
                    is_pinned: row.get::<_, i32>(5)? != 0,
                    created_at: row.get(6)?,
                })
            })
            .ok();

        Ok(item)
    }

    pub fn prune_old_items(&self, hours: i64) -> Result<Vec<String>, AppError> {
        let cutoff = chrono::Utc::now() - chrono::Duration::hours(hours);
        let cutoff_str = cutoff.to_rfc3339();

        let mut stmt = self.conn.prepare(
            "SELECT image_path FROM clipboard_items
             WHERE is_pinned = 0 AND created_at < ?1 AND image_path IS NOT NULL",
        )?;

        let image_paths: Vec<String> = stmt
            .query_map(params![cutoff_str], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();

        self.conn.execute(
            "DELETE FROM clipboard_items WHERE is_pinned = 0 AND created_at < ?1",
            params![cutoff_str],
        )?;

        Ok(image_paths)
    }

    pub fn clear_unpinned(&self) -> Result<Vec<String>, AppError> {
        let mut stmt = self.conn.prepare(
            "SELECT image_path FROM clipboard_items
             WHERE is_pinned = 0 AND image_path IS NOT NULL",
        )?;

        let image_paths: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .filter_map(|r| r.ok())
            .collect();

        self.conn
            .execute("DELETE FROM clipboard_items WHERE is_pinned = 0", [])?;

        Ok(image_paths)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn setup_db() -> (Database, TempDir) {
        let tmp = TempDir::new().unwrap();
        let db = Database::new(tmp.path()).unwrap();
        (db, tmp)
    }

    fn make_item(text: &str, hash: &str) -> ClipboardItem {
        ClipboardItem {
            id: uuid::Uuid::new_v4().to_string(),
            content_type: ContentType::Text,
            content_text: Some(text.to_string()),
            content_hash: hash.to_string(),
            image_path: None,
            is_pinned: false,
            created_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    #[test]
    fn test_insert_and_get() {
        let (db, _tmp) = setup_db();
        let item = make_item("hello world", "hash1");
        db.insert_item(&item).unwrap();

        let items = db.get_items(10, 0).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].content_text.as_deref(), Some("hello world"));
    }

    #[test]
    fn test_dedup_by_hash() {
        let (db, _tmp) = setup_db();
        let item1 = make_item("hello", "same_hash");
        let item2 = make_item("hello", "same_hash");
        db.insert_item(&item1).unwrap();
        db.insert_item(&item2).unwrap();

        let items = db.get_items(10, 0).unwrap();
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn test_toggle_pin() {
        let (db, _tmp) = setup_db();
        let item = make_item("pin me", "hash_pin");
        db.insert_item(&item).unwrap();

        let pinned = db.toggle_pin(&item.id).unwrap();
        assert!(pinned);

        let pinned = db.toggle_pin(&item.id).unwrap();
        assert!(!pinned);
    }

    #[test]
    fn test_delete_item() {
        let (db, _tmp) = setup_db();
        let item = make_item("delete me", "hash_del");
        db.insert_item(&item).unwrap();

        db.delete_item(&item.id).unwrap();
        let items = db.get_items(10, 0).unwrap();
        assert!(items.is_empty());
    }

    #[test]
    fn test_search() {
        let (db, _tmp) = setup_db();
        let item = make_item("the quick brown fox jumps", "hash_search");
        db.insert_item(&item).unwrap();

        let results = db.search_items("quick fox").unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_clear_unpinned_preserves_pinned() {
        let (db, _tmp) = setup_db();

        let mut pinned_item = make_item("pinned", "hash_pinned");
        pinned_item.is_pinned = true;
        db.insert_item(&pinned_item).unwrap();

        let unpinned_item = make_item("unpinned", "hash_unpinned");
        db.insert_item(&unpinned_item).unwrap();

        db.clear_unpinned().unwrap();
        let items = db.get_items(10, 0).unwrap();
        assert_eq!(items.len(), 1);
        assert!(items[0].is_pinned);
    }

    #[test]
    fn test_get_item_by_hash() {
        let (db, _tmp) = setup_db();
        let item = make_item("find by hash", "unique_hash");
        db.insert_item(&item).unwrap();

        let found = db.get_item_by_hash("unique_hash").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, item.id);

        let not_found = db.get_item_by_hash("nonexistent").unwrap();
        assert!(not_found.is_none());
    }
}
