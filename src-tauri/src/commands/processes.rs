// WinPilot – arka plan (süreç) yöneticisi komutları.

use std::sync::Arc;

use tauri::State;

use crate::commands::monitor::blocking;
use crate::error::AppError;
use crate::models::processes::ProcessInfo;
use crate::services::processes;
use crate::AppState;

/// Çalışan tüm süreçleri gerçek verilerle listeler.
#[tauri::command]
pub async fn list_processes(state: State<'_, AppState>) -> Result<Vec<ProcessInfo>, AppError> {
    let system: Arc<std::sync::Mutex<sysinfo::System>> = state.process_system.clone();
    let own_pid = state.own_pid;
    let parent_pid = state.parent_pid;
    blocking(move || {
        let mut guard = system
            .lock()
            .map_err(|_| AppError::Unexpected("Süreç listesi kilidine erişilemedi.".into()))?;
        Ok(processes::list_processes(&mut guard, own_pid, parent_pid))
    })
    .await
}

/// Bir süreci sonlandırır (korumalı süreçler reddedilir).
#[tauri::command]
pub async fn kill_process(state: State<'_, AppState>, pid: u32) -> Result<String, AppError> {
    let system: Arc<std::sync::Mutex<sysinfo::System>> = state.process_system.clone();
    let db = state.db.clone();
    let own_pid = state.own_pid;
    let parent_pid = state.parent_pid;
    blocking(move || {
        let mut guard = system
            .lock()
            .map_err(|_| AppError::Unexpected("Süreç listesi kilidine erişilemedi.".into()))?;
        processes::kill_process(&db, &mut guard, own_pid, parent_pid, pid)
    })
    .await
}
