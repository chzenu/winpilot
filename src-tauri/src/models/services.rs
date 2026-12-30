use serde::Serialize;

/// Servis yöneticisinde listelenen bir Windows servisi.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceInfo {
    pub name: String,
    pub display_name: String,
    pub description: String,
    /// "running" | "stopped" | "starting" | "stopping" | "paused" | "unknown"
    pub state: String,
    /// "auto" | "manual" | "disabled" | "system" | "unknown"
    pub start_type: String,
    pub pid: Option<u32>,
    pub binary_path: String,
    pub account: String,
    /// Sistem kararlılığı, güvenlik veya güncelleme bileşeni olduğu için korunuyor mu?
    pub is_critical: bool,
    pub protection_reason: Option<String>,
}

/// `set_service_start_type` döndürdüğü sonuç.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStartTypeResult {
    pub service: String,
    pub start_type: String,
    /// Sistem değişikliği kaydı oluştu mu?
    pub changed: bool,
}

/// `set_service_running` döndürdüğü sonuç.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceRunResult {
    pub service: String,
    pub running: bool,
}

/// `undo_all_changes` / toplu geri alma özeti.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UndoSummary {
    pub undone: usize,
    pub failed: Vec<String>,
}

/// `%APPDATA%\WinPilot\backups` altında saklanan bir JSON yedeği.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    /// Dosya adı (örn. `winpilot-yedek-1766...json`).
    pub name: String,
    pub created_at: i64,
    pub change_count: usize,
    pub size_bytes: u64,
}

/// `restore_backup` sonucu.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreSummary {
    pub applied: usize,
    pub unchanged: usize,
    pub failed: Vec<String>,
}

/// `apply_optimization` toplu uygulama özeti.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptimizeSummary {
    pub applied_count: usize,
    pub applied_titles: Vec<String>,
    pub failures: Vec<String>,
}
