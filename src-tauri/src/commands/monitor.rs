// WinPilot – canlı izleme komutları.

use std::sync::{Arc, Mutex};

use tauri::State;

use crate::error::AppError;
use crate::models::monitor::LiveMetrics;
use crate::services::monitor::Monitor;
use crate::AppState;

/// Bloklayıcı bir görevi çalıştırır ve sonucu döndürür.
pub(crate) async fn blocking<T, F>(task: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppError> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|e| AppError::Unexpected(format!("Arka plan görevi başarısız: {e}")))?
}

/// Anlık CPU / RAM / GPU / disk ölçümlerini döndürür.
#[tauri::command]
pub async fn get_live_metrics(state: State<'_, AppState>) -> Result<LiveMetrics, AppError> {
    let monitor: Arc<Mutex<Monitor>> = state.monitor.clone();
    blocking(move || {
        let mut guard = monitor
            .lock()
            .map_err(|_| AppError::Unexpected("İzleyici kilidine erişilemedi.".into()))?;
        Ok(guard.sample())
    })
    .await
}
