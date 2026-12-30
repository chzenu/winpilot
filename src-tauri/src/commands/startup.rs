// WinPilot – başlangıç (startup) yöneticisi komutları.

use tauri::State;

use crate::commands::monitor::blocking;
use crate::error::AppError;
use crate::models::startup::{StartupEntry, StartupToggleResult};
use crate::services::startup;
use crate::AppState;

/// Windows açılışında otomatik başlayan tüm öğeleri listeler.
#[tauri::command]
pub async fn list_startup() -> Result<Vec<StartupEntry>, AppError> {
    blocking(startup::list_startup).await
}

/// Bir başlangıç öğesini etkinleştirir veya devre dışı bırakır (geri alınabilir).
#[tauri::command]
pub async fn set_startup_enabled(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<StartupToggleResult, AppError> {
    let db = state.db.clone();
    blocking(move || startup::set_startup_enabled(&db, &id, enabled)).await
}
