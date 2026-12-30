use serde::Serialize;

/// Bir ekran kartına ait anlık veriler (sysinfo / DXGI + PDH).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    /// GPU motor kullanımı (%). İlk örnekte henüz hesaplanamadıysa `None`.
    pub usage_percent: Option<f32>,
    /// Ayrılmış ekran kartı belleğinden kullanılan miktar (bayt).
    pub memory_used_bytes: Option<u64>,
    /// Ayrılmış toplam ekran kartı belleği (bayt).
    pub memory_total_bytes: Option<u64>,
}

/// Bir disk bölümüne ait anlık kullanım ve giriş/çıkış hızı.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskInfo {
    pub name: String,
    pub mount_point: String,
    pub file_system: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
    pub usage_percent: f32,
    pub read_bytes_per_sec: u64,
    pub write_bytes_per_sec: u64,
    pub is_removable: bool,
}

/// Canlı izlemede gösterilen en yüksek bellek kullanan süreç özeti.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProcessSummary {
    pub pid: u32,
    pub name: String,
    pub memory_bytes: u64,
    pub cpu_usage: f32,
}

/// `get_live_metrics` komutunun dönüş tipi: tek bir örnekleme.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveMetrics {
    /// Örnekleme zamanı (Unix epoch, milisaniye).
    pub sampled_at: u64,
    /// Tüm sistemin anlık CPU kullanımı (%).
    pub cpu_usage: f32,
    /// Mantıksal çekirdek başına kullanım (%).
    pub per_core: Vec<f32>,
    pub memory_used_bytes: u64,
    pub memory_total_bytes: u64,
    pub memory_usage_percent: f32,
    pub gpus: Vec<GpuInfo>,
    pub disks: Vec<DiskInfo>,
    /// Tüm disklerin toplam okuma/yazma hızı (bayt/sn).
    pub disk_read_bytes_per_sec: u64,
    pub disk_write_bytes_per_sec: u64,
    pub process_count: usize,
    pub uptime_seconds: u64,
    pub top_processes: Vec<ProcessSummary>,
}
