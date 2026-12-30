use serde::Serialize;

/// Optimizasyon / değişiklik geçmişindeki bir kayıt.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: i64,
    /// Unix epoch (saniye).
    pub created_at: i64,
    /// "optimize" | "startup" | "service" | "tweak" | "gaming" | "restore"
    pub category: String,
    pub title: String,
    pub detail: String,
    pub success: bool,
    pub undoable: bool,
}

/// Geri alınabilir bir sistem değişikliği kaydı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeRecord {
    pub id: i64,
    pub created_at: i64,
    /// Geri alındığı zaman (Unix saniye); alınmadıysa `None`.
    pub reverted_at: Option<i64>,
    /// Değişikliğin türü: "registry_value" | "startup_registry" | "startup_folder" |
    /// "service_start_type" | "power_plan" | "tweak_note"
    pub kind: String,
    pub title: String,
    pub description: String,
    pub undoable: bool,
    /// Önceki değerin kullanıcıya gösterilebilir özeti.
    pub previous_value: String,
    /// Değişiklik geri alındı mı?
    pub undone: bool,
    /// Değişikliği doğuran geçmiş kaydı.
    pub history_id: Option<i64>,
}

/// Veritabanında saklanan, geri alma için gereken ham veri.
#[derive(Debug, Clone)]
pub struct ChangePayload {
    pub record: ChangeRecord,
    pub payload: String,
}
