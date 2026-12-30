// WinPilot – servis yöneticisi komutları.

use tauri::State;

use crate::commands::monitor::blocking;
use crate::error::AppError;
use crate::models::services::{ServiceInfo, ServiceRunResult, ServiceStartTypeResult};
use crate::services::services;
use crate::AppState;

/// Sistemdeki tüm Win32 servislerini listeler.
#[tauri::command]
pub async fn list_services() -> Result<Vec<ServiceInfo>, AppError> {
    blocking(services::list_services).await
}

/// Bir servisin başlangıç türünü değiştirir ("auto" | "manual" | "disabled").
#[tauri::command]
pub async fn set_service_start_type(
    state: State<'_, AppState>,
    service: String,
    start_type: String,
) -> Result<ServiceStartTypeResult, AppError> {
    let db = state.db.clone();
    blocking(move || services::set_start_type(&db, &service, &start_type)).await
}

/// Bir servisi başlatır veya durdurur (bazı servisler için yönetici izni gerekir).
#[tauri::command]
pub async fn set_service_running(
    state: State<'_, AppState>,
    service: String,
    running: bool,
) -> Result<ServiceRunResult, AppError> {
    let db = state.db.clone();
    blocking(move || services::set_running(&db, &service, running)).await
}
