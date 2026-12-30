use serde::Serialize;

/// Bir ince ayarın / optimizasyon önerisinin kullanıcıya gösterilen tanımı ve anlık durumu.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TweakInfo {
    pub id: String,
    /// "privacy" | "appearance" | "gaming"
    pub group: String,
    pub group_label: String,
    pub title: String,
    /// Ayarın ne yaptığı.
    pub description: String,
    /// Beklenen fayda.
    pub benefit: String,
    /// Olası yan etki / ödün.
    pub side_effect: String,
    pub requires_admin: bool,
    /// Bu Windows sürümünde uygulanabilir mi? (örn. Home sürümünde telemetri ilkesi yok sayılır)
    pub available: bool,
    pub unavailable_reason: Option<String>,
    /// Tek tık optimizasyonunda varsayılan olarak seçili mi?
    pub optimize_default: bool,
    /// Ayar şu anda sistemde uygulanmış durumda mı? (gerçek kayıt defterinden okunur)
    pub applied: bool,
}

/// Oyun modunun gerçek sistem durumundan okunan özeti.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GamingStatus {
    /// Oyun modunun tüm bileşenleri etkin mi?
    pub active: bool,
    pub game_dvr_off: bool,
    pub notifications_off: bool,
    pub high_performance_active: bool,
    pub high_performance_available: bool,
    pub power_plan_guid: String,
    pub power_plan_name: String,
}
