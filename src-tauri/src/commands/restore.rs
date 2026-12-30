// WinPilot – geçmiş, geri alma ve yedekleme komutları.

use tauri::State;

use crate::commands::monitor::blocking;
use crate::error::AppError;
use crate::models::history::{ChangeRecord, HistoryEntry};
use crate::models::services::{BackupInfo, RestoreSummary, UndoSummary};
use crate::services::{backups, changes};
use crate::AppState;

/// En yeni geçmiş kayıtlarını döndürür.
#[tauri::command]
pub async fn get_history(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<HistoryEntry>, AppError> {
    let db = state.db.clone();
    blocking(move || db.list_history(limit.unwrap_or(100).clamp(1, 500))).await
}

/// Geri alınabilir değişiklik kayıtlarını döndürür (`only_pending` varsayılanı `true`).
#[tauri::command]
pub async fn list_changes(
    state: State<'_, AppState>,
    only_pending: Option<bool>,
) -> Result<Vec<ChangeRecord>, AppError> {
    let db = state.db.clone();
    blocking(move || db.list_changes(only_pending.unwrap_or(true))).await
}

/// Tek bir değişikliği geri alır.
#[tauri::command]
pub async fn undo_change(state: State<'_, AppState>, id: i64) -> Result<(), AppError> {
    let db = state.db.clone();
    blocking(move || changes::undo_change(&db, id)).await
}

/// Bekleyen tüm değişiklikleri en yeniden eskiye doğru geri alır.
#[tauri::command]
pub async fn undo_all_changes(state: State<'_, AppState>) -> Result<UndoSummary, AppError> {
    let db = state.db.clone();
    blocking(move || Ok(changes::undo_all(&db))).await
}

/// Kayıtlı JSON yedeklerini listeler.
#[tauri::command]
pub async fn list_backups() -> Result<Vec<BackupInfo>, AppError> {
    blocking(backups::list_backups).await
}

/// Bekleyen değişikliklerden yeni bir JSON yedeği oluşturur.
#[tauri::command]
pub async fn create_backup(state: State<'_, AppState>) -> Result<BackupInfo, AppError> {
    let db = state.db.clone();
    blocking(move || backups::create_backup(&db)).await
}

/// Bir yedeği yeniden uygular.
#[tauri::command]
pub async fn restore_backup(
    state: State<'_, AppState>,
    name: String,
) -> Result<RestoreSummary, AppError> {
    let db = state.db.clone();
    blocking(move || backups::restore_backup(&db, &name)).await
}

/// Bir yedek dosyasını siler.
#[tauri::command]
pub async fn delete_backup(name: String) -> Result<(), AppError> {
    blocking(move || backups::delete_backup(&name)).await
}
