use serde::Serialize;

/// Arka plan yöneticisinde listelenen bir çalışan süreç.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    /// Çalıştırılabilir dosyanın tam yolu (okunamazsa `None`).
    pub exe_path: Option<String>,
    /// Sürecin sahibi olan kullanıcı hesabı (çözülemezse `None`).
    pub user: Option<String>,
    /// Son örneklemeden bu yana CPU kullanımı (%).
    pub cpu_usage: f32,
    /// Fiziksel bellek kullanımı (bayt).
    pub memory_bytes: u64,
    /// Sürecin başlama zamanı (Unix epoch, saniye).
    pub started_at: u64,
    /// "Run" / "Sleep" / "Idle" gibi sysinfo durumu.
    pub status: String,
    /// WinPilot bu süreci sonlandırmayı güvenlik gereği engelliyor mu?
    pub is_protected: bool,
    pub protection_reason: Option<String>,
}
