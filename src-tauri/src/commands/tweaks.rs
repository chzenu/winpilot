// WinPilot – ince ayarlar, güç planları ve oyun modu komutları.

use tauri::State;

use crate::commands::monitor::blocking;
use crate::error::AppError;
use crate::models::services::OptimizeSummary;
use crate::models::tweaks::{GamingStatus, TweakInfo};
use crate::platform::power::PowerPlan;
use crate::services::tweaks;
use crate::AppState;

/// Tüm ayarları gerçek sistem durumlarıyla listeler.
#[tauri::command]
pub async fn list_tweaks() -> Result<Vec<TweakInfo>, AppError> {
    blocking(|| Ok(tweaks::list_tweaks())).await
}

/// Tek bir ayarı uygular (`enabled = true`) veya Windows varsayılanına döndürür.
/// Sistemde gerçek bir değişiklik yapıldıysa `true` döner.
#[tauri::command]
pub async fn set_tweak(
    state: State<'_, AppState>,
    id: String,
    enabled: bool,
) -> Result<bool, AppError> {
    let db = state.db.clone();
    blocking(move || tweaks::set_tweak(&db, &id, enabled, "tweak", None)).await
}

/// Tek tık optimizasyon: seçilen tüm ayarları uygular.
#[tauri::command]
pub async fn apply_optimization(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<OptimizeSummary, AppError> {
    let db = state.db.clone();
    blocking(move || tweaks::apply_optimization(&db, &ids)).await
}

/// Oyun modunun gerçek sistem durumunu döndürür.
#[tauri::command]
pub async fn get_gaming_status() -> Result<GamingStatus, AppError> {
    blocking(tweaks::gaming_status).await
}

/// Oyun modunu açar veya kapatır (geri alınabilir).
#[tauri::command]
pub async fn set_gaming_mode(
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<GamingStatus, AppError> {
    let db = state.db.clone();
    blocking(move || tweaks::set_gaming_mode(&db, enabled)).await
}

/// Sistemde tanımlı güç planlarını listeler.
#[tauri::command]
pub async fn list_power_plans() -> Result<Vec<PowerPlan>, AppError> {
    blocking(crate::platform::power::list_power_plans).await
}

/// Etkin güç planını değiştirir ve güncel listeyi döndürür.
#[tauri::command]
pub async fn set_power_plan(
    state: State<'_, AppState>,
    guid: String,
) -> Result<Vec<PowerPlan>, AppError> {
    let db = state.db.clone();
    blocking(move || tweaks::set_power_plan(&db, &guid)).await
}
