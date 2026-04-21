use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::error::{Result, ServerError};
use crate::models::*;

pub struct Database {
    conn: Mutex<rusqlite::Connection>,
    data_dir: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DropSearchResult {
    pub id: String,
    pub content_type: String,
    pub preview: String,
    pub status: String,
    pub source: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PaginatedResult<T> {
    pub items: Vec<T>,
    pub total: usize,
    pub limit: usize,
    pub offset: usize,
}

impl Database {
    pub fn new(db_path: &Path, data_dir: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::create_dir_all(data_dir.join("assets/images"))?;
        std::fs::create_dir_all(data_dir.join("assets/files"))?;
        std::fs::create_dir_all(data_dir.join("assets/voice"))?;

        let conn = rusqlite::Connection::open(db_path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;")?;

        let db = Self {
            conn: Mutex::new(conn),
            data_dir: data_dir.to_path_buf(),
        };
        db.create_tables()?;
        Ok(db)
    }

    fn create_tables(&self) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS drops (
                id TEXT PRIMARY KEY,
                content_type TEXT NOT NULL,
                preview TEXT NOT NULL DEFAULT '',
                searchable_text TEXT NOT NULL DEFAULT '',
                status TEXT NOT NULL DEFAULT 'raw',
                source TEXT NOT NULL DEFAULT 'manual',
                tags TEXT NOT NULL DEFAULT '[]',
                related_framework_ids TEXT NOT NULL DEFAULT '[]',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                data TEXT NOT NULL DEFAULT '{}'
            );
            CREATE INDEX IF NOT EXISTS idx_drops_status ON drops(status);
            CREATE INDEX IF NOT EXISTS idx_drops_created_at ON drops(created_at);
            CREATE INDEX IF NOT EXISTS idx_drops_updated_at ON drops(updated_at);
            "
        )?;

        // FTS5 virtual table
        let fts_exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='drops_fts'",
                [],
                |row| row.get::<_, bool>(0),
            )
            .unwrap_or(false);

        if !fts_exists {
            conn.execute_batch(
                "CREATE VIRTUAL TABLE drops_fts USING fts5(
                    id UNINDEXED,
                    searchable_text,
                    preview,
                    content='drops',
                    content_rowid='rowid'
                );
                CREATE TRIGGER drops_ai AFTER INSERT ON drops BEGIN
                    INSERT INTO drops_fts(rowid, id, searchable_text, preview)
                    VALUES (new.rowid, new.id, new.searchable_text, new.preview);
                END;
                CREATE TRIGGER drops_ad AFTER DELETE ON drops BEGIN
                    INSERT INTO drops_fts(drops_fts, rowid, id, searchable_text, preview)
                    VALUES ('delete', old.rowid, old.id, old.searchable_text, old.preview);
                END;
                CREATE TRIGGER drops_au AFTER UPDATE ON drops BEGIN
                    INSERT INTO drops_fts(drops_fts, rowid, id, searchable_text, preview)
                    VALUES ('delete', old.rowid, old.id, old.searchable_text, old.preview);
                    INSERT INTO drops_fts(rowid, id, searchable_text, preview)
                    VALUES (new.rowid, new.id, new.searchable_text, new.preview);
                END;
                "
            )?;
        }

        Ok(())
    }

    fn extract_drop_text(drop: &Drop) -> (&'static str, String, String) {
        let (content_type, preview, searchable) = match &drop.content {
            DropContent::Text { text } => ("text", text.clone(), text.clone()),
            DropContent::Url { url, title } => {
                let preview = title.clone().unwrap_or_default();
                ("url", preview.clone(), format!("{} {}", url, preview))
            }
            DropContent::Image { path, ocr_text } => {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                let searchable = ocr_text.clone().unwrap_or_default();
                ("image", name, searchable)
            }
            DropContent::File { path, file_type } => {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                ("file", name.clone(), format!("{} {}", file_type, name))
            }
            DropContent::Voice { path, transcription } => {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
                let searchable = transcription.clone().unwrap_or_default();
                ("voice", name, searchable)
            }
        };
        (content_type, preview, searchable)
    }

    pub fn create_drop(&self, drop: &Drop) -> Result<()> {
        let (content_type, preview, searchable_text) = Self::extract_drop_text(drop);
        let data = serde_json::to_string(drop)?;
        let tags = serde_json::to_string(&drop.metadata.tags)?;
        let related = serde_json::to_string(&drop.metadata.related_framework_ids)?;
        let source = match drop.metadata.source {
            DropSource::ShareSheet => "sharesheet",
            DropSource::Hotkey => "hotkey",
            DropSource::Browser => "browser",
            DropSource::Manual => "manual",
        };
        let status = match drop.status {
            DropStatus::Raw => "raw",
            DropStatus::Processed => "processed",
            DropStatus::Archived => "archived",
        };

        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO drops (id, content_type, preview, searchable_text, status, source, tags, related_framework_ids, created_at, updated_at, data)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            rusqlite::params![
                drop.id.to_string(),
                content_type,
                preview,
                searchable_text,
                status,
                source,
                tags,
                related,
                drop.created_at.to_rfc3339(),
                drop.updated_at.to_rfc3339(),
                data,
            ],
        )?;
        Ok(())
    }

    pub fn get_drop(&self, id: &str) -> Result<Option<Drop>> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;
        let mut stmt = conn.prepare("SELECT data FROM drops WHERE id = ?1")?;
        let result = stmt.query_row(rusqlite::params![id], |row| {
            let data: String = row.get(0)?;
            Ok(data)
        });

        match result {
            Ok(data) => {
                let drop: Drop = serde_json::from_str(&data)?;
                Ok(Some(drop))
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(ServerError::Database(e.to_string())),
        }
    }

    pub fn list_drops(&self, status: Option<&str>, limit: usize, offset: usize) -> Result<PaginatedResult<DropSearchResult>> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;

        let (total, items) = if let Some(s) = status {
            let total: usize = conn.query_row(
                "SELECT COUNT(*) FROM drops WHERE status = ?1",
                rusqlite::params![s],
                |row| row.get(0),
            )?;
            let mut stmt = conn.prepare(
                "SELECT id, content_type, preview, status, source, created_at, updated_at
                 FROM drops WHERE status = ?1 ORDER BY created_at DESC LIMIT ?2 OFFSET ?3"
            )?;
            let items = stmt.query_map(rusqlite::params![s, limit, offset], |row| {
                Ok(DropSearchResult {
                    id: row.get(0)?,
                    content_type: row.get(1)?,
                    preview: row.get(2)?,
                    status: row.get(3)?,
                    source: row.get(4)?,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            })?.filter_map(|r| r.ok()).collect();
            (total, items)
        } else {
            let total: usize = conn.query_row(
                "SELECT COUNT(*) FROM drops",
                [],
                |row| row.get(0),
            )?;
            let mut stmt = conn.prepare(
                "SELECT id, content_type, preview, status, source, created_at, updated_at
                 FROM drops ORDER BY created_at DESC LIMIT ?1 OFFSET ?2"
            )?;
            let items = stmt.query_map(rusqlite::params![limit, offset], |row| {
                Ok(DropSearchResult {
                    id: row.get(0)?,
                    content_type: row.get(1)?,
                    preview: row.get(2)?,
                    status: row.get(3)?,
                    source: row.get(4)?,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            })?.filter_map(|r| r.ok()).collect();
            (total, items)
        };

        Ok(PaginatedResult { items, total, limit, offset })
    }

    /// List drops as full Drop objects (from the `data` JSON column).
    /// Used by the sync API which needs complete content and metadata.
    pub fn list_full_drops(
        &self,
        status: Option<&str>,
        updated_since: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> Result<PaginatedResult<Drop>> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;

        // Build WHERE clause dynamically
        let mut where_clauses = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

        if let Some(s) = status {
            where_clauses.push(format!("status = ?{}", params.len() + 1));
            params.push(Box::new(s.to_string()));
        }
        if let Some(since) = updated_since {
            where_clauses.push(format!("updated_at > ?{}", params.len() + 1));
            params.push(Box::new(since.to_string()));
        }

        let where_sql = if where_clauses.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", where_clauses.join(" AND "))
        };

        let count_sql = format!("SELECT COUNT(*) FROM drops {}", where_sql);
        let data_sql = format!(
            "SELECT data FROM drops {} ORDER BY updated_at DESC LIMIT ?{} OFFSET ?{}",
            where_sql,
            params.len() + 1,
            params.len() + 2,
        );

        let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();

        let total: usize = conn.query_row(&count_sql, param_refs.as_slice(), |row| row.get(0))?;

        // Need to re-build param refs with limit/offset appended
        let mut full_params: Vec<Box<dyn rusqlite::types::ToSql>> = params;
        full_params.push(Box::new(limit as i64));
        full_params.push(Box::new(offset as i64));
        let full_refs: Vec<&dyn rusqlite::types::ToSql> = full_params.iter().map(|p| p.as_ref()).collect();

        let mut stmt = conn.prepare(&data_sql)?;
        let items: Vec<Drop> = stmt
            .query_map(full_refs.as_slice(), |row| {
                let data: String = row.get(0)?;
                Ok(data)
            })?
            .filter_map(|r| r.ok())
            .filter_map(|data| serde_json::from_str::<Drop>(&data).ok())
            .collect();

        Ok(PaginatedResult { items, total, limit, offset })
    }

    pub fn search_drops(&self, query: &str, limit: usize, offset: usize) -> Result<PaginatedResult<DropSearchResult>> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;

        let fts_query = format!("{}*", query.replace('*', ""));

        let total: usize = conn.query_row(
            "SELECT COUNT(*) FROM drops_fts WHERE drops_fts MATCH ?1",
            rusqlite::params![fts_query],
            |row| row.get(0),
        ).unwrap_or(0);

        let mut stmt = conn.prepare(
            "SELECT d.id, d.content_type, d.preview, d.status, d.source, d.created_at, d.updated_at
             FROM drops_fts f
             JOIN drops d ON d.id = f.id
             WHERE drops_fts MATCH ?1
             ORDER BY d.created_at DESC
             LIMIT ?2 OFFSET ?3"
        )?;

        let items = stmt.query_map(rusqlite::params![fts_query, limit, offset], |row| {
            Ok(DropSearchResult {
                id: row.get(0)?,
                content_type: row.get(1)?,
                preview: row.get(2)?,
                status: row.get(3)?,
                source: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?.filter_map(|r| r.ok()).collect();

        Ok(PaginatedResult { items, total, limit, offset })
    }

    pub fn update_drop(&self, drop: &Drop) -> Result<Drop> {
        let (content_type, preview, searchable_text) = Self::extract_drop_text(drop);
        let data = serde_json::to_string(drop)?;
        let tags = serde_json::to_string(&drop.metadata.tags)?;
        let related = serde_json::to_string(&drop.metadata.related_framework_ids)?;
        let source = match drop.metadata.source {
            DropSource::ShareSheet => "sharesheet",
            DropSource::Hotkey => "hotkey",
            DropSource::Browser => "browser",
            DropSource::Manual => "manual",
        };
        let status = match drop.status {
            DropStatus::Raw => "raw",
            DropStatus::Processed => "processed",
            DropStatus::Archived => "archived",
        };

        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;
        let rows = conn.execute(
            "UPDATE drops SET content_type=?1, preview=?2, searchable_text=?3, status=?4, source=?5,
             tags=?6, related_framework_ids=?7, updated_at=?8, data=?9 WHERE id=?10",
            rusqlite::params![
                content_type, preview, searchable_text, status, source,
                tags, related, drop.updated_at.to_rfc3339(), data,
                drop.id.to_string(),
            ],
        )?;

        if rows == 0 {
            return Err(ServerError::NotFound(format!("Drop not found: {}", drop.id)));
        }
        Ok(drop.clone())
    }

    pub fn delete_drop(&self, id: &str) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| ServerError::Database(e.to_string()))?;
        let rows = conn.execute("DELETE FROM drops WHERE id = ?1", rusqlite::params![id])?;
        if rows == 0 {
            return Err(ServerError::NotFound(format!("Drop not found: {}", id)));
        }
        Ok(())
    }

    pub fn save_asset(&self, category: &str, extension: &str, data: &[u8]) -> Result<PathBuf> {
        let filename = format!("{}.{}", uuid::Uuid::new_v4(), extension);
        let dir = self.data_dir.join("assets").join(category);
        std::fs::create_dir_all(&dir)?;
        let path = dir.join(&filename);
        std::fs::write(&path, data)?;
        Ok(PathBuf::from(format!("assets/{}/{}", category, filename)))
    }

    #[allow(dead_code)]
    pub fn asset_path(&self, relative: &Path) -> PathBuf {
        self.data_dir.join(relative)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use tempfile::TempDir;

    fn test_db() -> (Database, TempDir) {
        let dir = TempDir::new().unwrap();
        let db_path = dir.path().join("test.db");
        let db = Database::new(&db_path, dir.path()).unwrap();
        (db, dir)
    }

    fn make_drop(text: &str) -> Drop {
        Drop {
            id: uuid::Uuid::new_v4(),
            content: DropContent::Text { text: text.to_string() },
            metadata: DropMetadata {
                source: DropSource::Manual,
                tags: vec![],
                related_framework_ids: vec![],
            },
            created_at: Utc::now(),
            updated_at: Utc::now(),
            status: DropStatus::Raw,
        }
    }

    #[test]
    fn test_create_and_get_drop() {
        let (db, _dir) = test_db();
        let drop = make_drop("hello world");
        db.create_drop(&drop).unwrap();

        let got = db.get_drop(&drop.id.to_string()).unwrap().unwrap();
        assert_eq!(got.id, drop.id);
        if let DropContent::Text { text } = &got.content {
            assert_eq!(text, "hello world");
        } else {
            panic!("Expected Text content");
        }
    }

    #[test]
    fn test_get_nonexistent_drop() {
        let (db, _dir) = test_db();
        let result = db.get_drop("nonexistent").unwrap();
        assert!(result.is_none());
    }

    #[test]
    fn test_list_drops() {
        let (db, _dir) = test_db();
        for i in 0..5 {
            let mut drop = make_drop(&format!("drop {}", i));
            if i >= 3 {
                drop.status = DropStatus::Processed;
            }
            db.create_drop(&drop).unwrap();
        }

        let all = db.list_drops(None, 10, 0).unwrap();
        assert_eq!(all.total, 5);
        assert_eq!(all.items.len(), 5);

        let raw = db.list_drops(Some("raw"), 10, 0).unwrap();
        assert_eq!(raw.total, 3);
    }

    #[test]
    fn test_search_drops() {
        let (db, _dir) = test_db();
        let d1 = make_drop("Rust programming language");
        let d2 = make_drop("Python data science");
        db.create_drop(&d1).unwrap();
        db.create_drop(&d2).unwrap();

        let results = db.search_drops("Rust", 10, 0).unwrap();
        assert_eq!(results.total, 1);
        assert_eq!(results.items[0].id, d1.id.to_string());
    }

    #[test]
    fn test_update_drop() {
        let (db, _dir) = test_db();
        let mut drop = make_drop("original");
        db.create_drop(&drop).unwrap();

        drop.content = DropContent::Text { text: "updated".to_string() };
        drop.updated_at = Utc::now();
        db.update_drop(&drop).unwrap();

        let got = db.get_drop(&drop.id.to_string()).unwrap().unwrap();
        if let DropContent::Text { text } = &got.content {
            assert_eq!(text, "updated");
        } else {
            panic!("Expected Text content");
        }
    }

    #[test]
    fn test_delete_drop() {
        let (db, _dir) = test_db();
        let drop = make_drop("to delete");
        db.create_drop(&drop).unwrap();
        db.delete_drop(&drop.id.to_string()).unwrap();
        assert!(db.get_drop(&drop.id.to_string()).unwrap().is_none());
    }

    #[test]
    fn test_delete_nonexistent() {
        let (db, _dir) = test_db();
        let result = db.delete_drop("nonexistent");
        assert!(result.is_err());
    }

    #[test]
    fn test_save_asset() {
        let (db, _dir) = test_db();
        let path = db.save_asset("images", "png", b"fake image data").unwrap();
        assert!(path.to_str().unwrap().starts_with("assets/images/"));
        assert!(path.to_str().unwrap().ends_with(".png"));

        let full_path = db.asset_path(&path);
        assert!(full_path.exists());
        assert_eq!(std::fs::read(&full_path).unwrap(), b"fake image data");
    }

    #[test]
    fn test_pagination() {
        let (db, _dir) = test_db();
        for i in 0..15 {
            let drop = make_drop(&format!("item {}", i));
            db.create_drop(&drop).unwrap();
        }

        let page1 = db.list_drops(None, 5, 0).unwrap();
        assert_eq!(page1.items.len(), 5);
        assert_eq!(page1.total, 15);

        let page3 = db.list_drops(None, 5, 10).unwrap();
        assert_eq!(page3.items.len(), 5);
        assert_eq!(page3.offset, 10);
    }

    #[test]
    fn test_url_drop_searchable() {
        let (db, _dir) = test_db();
        let drop = Drop {
            id: uuid::Uuid::new_v4(),
            content: DropContent::Url {
                url: "https://rust-lang.org".to_string(),
                title: Some("Rust Programming".to_string()),
            },
            metadata: DropMetadata {
                source: DropSource::Browser,
                tags: vec![],
                related_framework_ids: vec![],
            },
            created_at: Utc::now(),
            updated_at: Utc::now(),
            status: DropStatus::Raw,
        };
        db.create_drop(&drop).unwrap();

        let results = db.search_drops("Rust", 10, 0).unwrap();
        assert_eq!(results.total, 1);
    }
}
