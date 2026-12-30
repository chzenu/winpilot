use serde::Serialize;

/// Windows açılışında otomatik başlayan bir öğe (kayıt defteri veya başlangıç klasörü).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupEntry {
    /// Toggle için kullanılan kararlı kimlik, örn. "run:hkcu:OneDrive".
    pub id: String,
    pub name: String,
    /// Çalıştırılan komut veya kısayol yolu.
    pub command: String,
    /// Kullanıcıya gösterilen konum açıklaması.
    pub location: String,
    /// "registry" | "registry32" | "folder"
    pub source: String,
    /// Windows Başlangıç Onayı (StartupApproved) durumuna göre etkin mi?
    pub enabled: bool,
    /// Değiştirmek için yönetici izni gerekiyor mu?
    pub requires_admin: bool,
    /// Windows güvenlik bileşeni olduğu için devre dışı bırakılması engelleniyor mu?
    pub is_protected: bool,
    pub protection_reason: Option<String>,
}

/// `set_startup_enabled` sonrası dönen güncel durum.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupToggleResult {
    pub id: String,
    pub enabled: bool,
    /// Bir sistem değişikliği kaydı oluştu mu? (zaten istenen durumdaysa false)
    pub changed: bool,
}
