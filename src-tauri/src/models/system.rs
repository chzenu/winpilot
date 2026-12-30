use serde::Serialize;

/// Sistem hakkında tek seferlik (anlık) gerçek bilgiler.
///
/// FAZ 1'de yalnızca bu özet kullanılır. FAZ 2'de canlı CPU/RAM/GPU/disk
/// ölçümleri ayrı bir `metrics` modülü üzerinden akacaktır.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemInfo {
    /// Uygulama sürümü (Cargo.toml / tauri.conf.json ile aynı).
    pub app_version: String,
    /// Bilgisayar adı.
    pub hostname: String,
    /// İşletim sistemi sürümü, örn. "Windows 11 Pro".
    pub os_name: String,
    /// Sürüm adı, örn. "23H2".
    pub os_version: String,
    /// Derleme numarası, örn. "22631.4317".
    pub os_build: String,
    /// Mimari, örn. "x86_64".
    pub arch: String,
    /// İşlemci modeli, örn. "AMD Ryzen 7 5800X 8-Core Processor".
    pub cpu_model: String,
    /// Fiziksel çekirdek sayısı.
    pub cpu_physical_cores: usize,
    /// Mantıksal işlemci (iş parçacığı) sayısı.
    pub cpu_logical_cores: usize,
    /// Toplam fiziksel bellek (bayt).
    pub total_memory_bytes: u64,
    /// Şu an oturum açmış kullanıcının adı.
    pub current_user: String,
    /// Uygulama yönetici (elevated) yetkisiyle mi çalışıyor?
    pub is_elevated: bool,
    /// Komut çalıştığı anda sistemdeki süreç sayısı (anlık).
    pub process_count: usize,
}
