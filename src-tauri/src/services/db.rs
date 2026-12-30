// WinPilot – yerel SQLite veritabanı (geçmiş ve geri alma kayıtları).
//
// Veritabanı `%APPDATA%\WinPilot\winpilot.db` konumunda tutulur. Tüm erişim
// tek bir `Mutex<Connection>` üzerinden serileştirilir; yazma işlemleri
// kısadır ve arka plan görevlerinden çağrılabilir.

use std::path::PathBuf;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};

use crate::error::AppError;
use crate::models::history::{ChangePayload, ChangeRecord, HistoryEntry};
use crate::util::now_unix;

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS history (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at  INTEGER NOT NULL,
    category    TEXT    NOT NULL,
    title       TEXT    NOT NULL,
    detail      TEXT    NOT NULL,
    success     INTEGER NOT NULL,
    undoable    INTEGER NOT NULL,
    action_id   TEXT
);

CREATE TABLE IF NOT EXISTS changes (
    id             INTEGER PRIMARY KEY AUTOINCREMENT,
    created_at     INTEGER NOT NULL,
    reverted_at    INTEGER,
    history_id     INTEGER,
    kind           TEXT    NOT NULL,
    target_key     TEXT,
    title          TEXT    NOT NULL,
    description    TEXT    NOT NULL,
    undoable       INTEGER NOT NULL,
    previous_value TEXT    NOT NULL,
    payload        TEXT    NOT NULL,
    undone         INTEGER NOT NULL DEFAULT 0
);

CREATE INDEX IF NOT EXISTS idx_history_created ON history(created_at DESC);
CREATE INDEX IF NOT EXISTS idx_changes_undone ON changes(undone, created_at DESC);
"#;

pub struct Db {
    conn: Mutex<Connection>,
    path: Option<PathBuf>,
}

impl Db {
    /// Varsayılan konumdaki veritabanını açar (yoksa oluşturur).
    pub fn open_default() -> Result<Self, AppError> {
        let dir = data_dir()?;
        std::fs::create_dir_all(&dir)
            .map_err(|e| AppError::Database(format!("Veri klasörü oluşturulamadı: {e}")))?;
        let path = dir.join("winpilot.db");
        let conn = Connection::open(&path)
            .map_err(|e| AppError::Database(format!("Veritabanı açılamadı: {e}")))?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")
            .map_err(|e| AppError::Database(e.to_string()))?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            path: Some(path),
        })
    }

    fn init_schema(conn: &Connection) -> Result<(), AppError> {
        conn.execute_batch(SCHEMA)
            .map_err(|e| AppError::Database(format!("Veritabanı şeması kurulamadı: {e}")))?;
        // Eski sürümden yükseltilen veritabanlarında `target_key` sütunu yoksa ekle.
        let mut stmt = conn.prepare("PRAGMA table_info(changes)")?;
        let has_target_key = stmt
            .query_map([], |row| row.get::<_, String>(1))?
            .filter_map(Result::ok)
            .any(|col| col == "target_key");
        if !has_target_key {
            conn.execute("ALTER TABLE changes ADD COLUMN target_key TEXT", [])?;
        }
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_changes_target ON changes(target_key, undone)",
            [],
        )?;
        Ok(())
    }

    /// Testler için bellek içi veritabanı.
    #[cfg(test)]
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory().map_err(|e| AppError::Database(e.to_string()))?;
        Self::init_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
            path: None,
        })
    }

    pub fn path(&self) -> Option<&PathBuf> {
        self.path.as_ref()
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, AppError> {
        self.conn
            .lock()
            .map_err(|_| AppError::Database("Veritabanı kilidi zehirlendi".into()))
    }

    /// Geçmişe yeni bir kayıt ekler ve kimliğini döndürür.
    pub fn add_history(
        &self,
        category: &str,
        title: &str,
        detail: &str,
        success: bool,
        undoable: bool,
        action_id: Option<&str>,
    ) -> Result<i64, AppError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO history (created_at, category, title, detail, success, undoable, action_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                now_unix(),
                category,
                title,
                detail,
                success as i64,
                undoable as i64,
                action_id
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Geri alınabilir bir değişiklik kaydı ekler.
    #[allow(clippy::too_many_arguments)]
    pub fn add_change(
        &self,
        history_id: Option<i64>,
        kind: &str,
        title: &str,
        description: &str,
        undoable: bool,
        previous_value: &str,
        payload: &str,
    ) -> Result<i64, AppError> {
        self.add_change_with_target(
            history_id,
            kind,
            None,
            title,
            description,
            undoable,
            previous_value,
            payload,
        )
    }

    /// Hedef anahtarıyla birlikte geri alınabilir bir değişiklik kaydı ekler.
    #[allow(clippy::too_many_arguments)]
    pub fn add_change_with_target(
        &self,
        history_id: Option<i64>,
        kind: &str,
        target_key: Option<&str>,
        title: &str,
        description: &str,
        undoable: bool,
        previous_value: &str,
        payload: &str,
    ) -> Result<i64, AppError> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO changes (created_at, history_id, kind, target_key, title, description, undoable, previous_value, payload)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                now_unix(),
                history_id,
                kind,
                target_key,
                title,
                description,
                undoable as i64,
                previous_value,
                payload
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Aynı hedef anahtara ait etkin (henüz geri alınmamış) değişikliği getirir.
    pub fn find_pending_by_target(
        &self,
        target_key: &str,
    ) -> Result<Option<ChangePayload>, AppError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT id, created_at, reverted_at, kind, title, description, undoable, previous_value, undone, history_id, payload
                 FROM changes
                 WHERE target_key = ?1 AND undone = 0 AND undoable = 1
                 ORDER BY id DESC LIMIT 1",
                params![target_key],
                |row| {
                    let record = map_change(row)?;
                    let payload: String = row.get(10)?;
                    Ok(ChangePayload { record, payload })
                },
            )
            .optional()?;
        Ok(row)
    }

    /// Mevcut bekleyen kaydın başlık, açıklama ve yeni yükünü günceller (başlangıçtaki `previous_value` korunur).
    pub fn update_pending_change(
        &self,
        id: i64,
        title: &str,
        description: &str,
        payload: &str,
    ) -> Result<(), AppError> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE changes SET created_at = ?1, title = ?2, description = ?3, payload = ?4 WHERE id = ?5 AND undone = 0",
            params![now_unix(), title, description, payload, id],
        )?;
        Ok(())
    }

    /// En yeni geçmiş kayıtlarını döndürür.
    pub fn list_history(&self, limit: u32) -> Result<Vec<HistoryEntry>, AppError> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, created_at, category, title, detail, success, undoable
             FROM history ORDER BY created_at DESC, id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                created_at: row.get(1)?,
                category: row.get(2)?,
                title: row.get(3)?,
                detail: row.get(4)?,
                success: row.get::<_, i64>(5)? != 0,
                undoable: row.get::<_, i64>(6)? != 0,
            })
        })?;
        let mut entries = Vec::new();
        for row in rows {
            entries.push(row?);
        }
        Ok(entries)
    }

    /// Değişiklik kayıtlarını döndürür. `only_pending` ise yalnızca henüz geri alınmamış
    /// ve geri alınabilir kayıtlar listelenir.
    pub fn list_changes(&self, only_pending: bool) -> Result<Vec<ChangeRecord>, AppError> {
        let conn = self.lock()?;
        let sql = if only_pending {
            "SELECT id, created_at, reverted_at, kind, title, description, undoable, previous_value, undone, history_id
             FROM changes WHERE undone = 0 AND undoable = 1 ORDER BY created_at DESC, id DESC"
        } else {
            "SELECT id, created_at, reverted_at, kind, title, description, undoable, previous_value, undone, history_id
             FROM changes ORDER BY created_at DESC, id DESC LIMIT 200"
        };
        let mut stmt = conn.prepare(sql)?;
        let rows = stmt.query_map([], map_change)?;
        let mut changes = Vec::new();
        for row in rows {
            changes.push(row?);
        }
        Ok(changes)
    }

    /// Tek bir değişikliği ham yüküyle birlikte getirir.
    pub fn get_change(&self, id: i64) -> Result<Option<ChangePayload>, AppError> {
        let conn = self.lock()?;
        let row = conn
            .query_row(
                "SELECT id, created_at, reverted_at, kind, title, description, undoable, previous_value, undone, history_id, payload
                 FROM changes WHERE id = ?1",
                params![id],
                |row| {
                    let record = ChangeRecord {
                        id: row.get(0)?,
                        created_at: row.get(1)?,
                        reverted_at: row.get(2)?,
                        kind: row.get(3)?,
                        title: row.get(4)?,
                        description: row.get(5)?,
                        undoable: row.get::<_, i64>(6)? != 0,
                        previous_value: row.get(7)?,
                        undone: row.get::<_, i64>(8)? != 0,
                        history_id: row.get(9)?,
                    };
                    let payload: String = row.get(10)?;
                    Ok(ChangePayload { record, payload })
                },
            )
            .optional()?;
        Ok(row)
    }

    /// Değişikliği geri alındı olarak işaretler.
    pub fn mark_change_undone(&self, id: i64) -> Result<(), AppError> {
        let conn = self.lock()?;
        let changed = conn.execute(
            "UPDATE changes SET undone = 1, reverted_at = ?1 WHERE id = ?2 AND undone = 0",
            params![now_unix(), id],
        )?;
        if changed == 0 {
            return Err(AppError::InvalidOperation(
                "Bu değişiklik zaten geri alınmış veya bulunamadı.".into(),
            ));
        }
        Ok(())
    }
}

fn map_change(row: &rusqlite::Row<'_>) -> rusqlite::Result<ChangeRecord> {
    Ok(ChangeRecord {
        id: row.get(0)?,
        created_at: row.get(1)?,
        reverted_at: row.get(2)?,
        kind: row.get(3)?,
        title: row.get(4)?,
        description: row.get(5)?,
        undoable: row.get::<_, i64>(6)? != 0,
        previous_value: row.get(7)?,
        undone: row.get::<_, i64>(8)? != 0,
        history_id: row.get(9)?,
    })
}

/// Uygulama verileri için klasör: `%APPDATA%\WinPilot`.
pub fn data_dir() -> Result<PathBuf, AppError> {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        if !appdata.is_empty() {
            return Ok(PathBuf::from(appdata).join("WinPilot"));
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        if !local.is_empty() {
            return Ok(PathBuf::from(local).join("WinPilot"));
        }
    }
    Err(AppError::Database(
        "Uygulama veri klasörü belirlenemedi (APPDATA tanımlı değil)".into(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_and_changes_roundtrip() {
        let db = Db::open_in_memory().expect("bellek içi veritabanı açılmalı");

        let history_id = db
            .add_history(
                "tweak",
                "Test değişikliği",
                "Ayrıntı",
                true,
                true,
                Some("test"),
            )
            .unwrap();
        assert!(history_id > 0);

        let change_id = db
            .add_change(
                Some(history_id),
                "registry_value",
                "Test değeri",
                "Açıklama",
                true,
                "0",
                r#"{"hive":"HKCU"}"#,
            )
            .unwrap();

        let history = db.list_history(10).unwrap();
        assert_eq!(history.len(), 1);
        assert_eq!(history[0].title, "Test değişikliği");
        assert!(history[0].success);

        let pending = db.list_changes(true).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, change_id);

        let payload = db.get_change(change_id).unwrap().expect("kayıt bulunmalı");
        assert_eq!(payload.payload, r#"{"hive":"HKCU"}"#);

        db.mark_change_undone(change_id).unwrap();
        assert!(db.list_changes(true).unwrap().is_empty());
        assert!(
            db.mark_change_undone(change_id).is_err(),
            "ikinci kez geri alınamaz"
        );
    }
}
