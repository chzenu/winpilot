// WinPilot – canlı sistem izleme (CPU / RAM / GPU / disk).
//
// Tek bir `Monitor` örneği uygulama durumunda tutulur; her `sample()` çağrısı
// sysinfo'nun çekirdek, bellek, süreç, disk ve GPU (DXGI + PDH) sayaçlarını
// yeniler ve arayüz için tek bir ölçüm paketi döndürür.

use std::time::Instant;

use sysinfo::{Disks, Gpus, ProcessesToUpdate, System};

use crate::error::AppError;
use crate::models::monitor::{DiskInfo, GpuInfo, LiveMetrics, ProcessSummary};
use crate::util::now_unix_ms;

/// Canlı izlemede listelenen en yüksek bellek kullanan süreç sayısı.
const TOP_PROCESS_COUNT: usize = 5;

pub struct Monitor {
    sys: System,
    disks: Option<Disks>,
    gpus: Option<Gpus>,
    last_sample: Instant,
}

// `sysinfo::Gpus` Windows'ta PDH sorgu tanıtıcıları (`*mut c_void`) tutar ve bu
// yüzden otomatik olarak `Send` değildir. `Monitor` yalnızca tek bir mutex
// altında, aynı anda tek iş parçacığından erişildiği için iş parçacıkları
// arasında taşınması güvenlidir.
unsafe impl Send for Monitor {}

impl Monitor {
    /// İzleyiciyi başlatır ve CPU yüzdesi için ilk örneklemeyi alır.
    pub fn new() -> Result<Self, AppError> {
        let mut sys = System::new()
            .map_err(|e| AppError::SystemInfo(format!("İzleyici başlatılamadı: {e}")))?;
        sys.refresh_cpu_all();
        sys.refresh_memory();
        sys.refresh_processes(ProcessesToUpdate::All, true);

        // Disk ve GPU listeleri isteğe bağlıdır; olmadıklarında diğer ölçümler çalışmaya devam eder.
        let disks = Disks::new_with_refreshed_list().ok();
        let gpus = Gpus::new_with_refreshed_list().ok();

        Ok(Self {
            sys,
            disks,
            gpus,
            last_sample: Instant::now(),
        })
    }

    /// Yeni bir örnekleme alır.
    pub fn sample(&mut self) -> LiveMetrics {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_sample).as_secs_f64().max(0.2);
        self.last_sample = now;

        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        self.sys.refresh_processes(ProcessesToUpdate::All, true);

        let cpu_usage = self.sys.global_cpu_usage().clamp(0.0, 100.0);
        let per_core: Vec<f32> = self
            .sys
            .cpus()
            .iter()
            .map(|cpu| cpu.usage().clamp(0.0, 100.0))
            .collect();

        let memory_total_bytes = self.sys.total_memory();
        let memory_used_bytes = self.sys.used_memory();
        let memory_usage_percent = if memory_total_bytes > 0 {
            (memory_used_bytes as f64 / memory_total_bytes as f64 * 100.0) as f32
        } else {
            0.0
        };

        // --- GPU: DXGI adaptörleri + PDH kullanım sayaçları (sysinfo) ---
        let mut gpus = Vec::new();
        if let Some(gpu_list) = self.gpus.as_mut() {
            gpu_list.refresh(false);
            for gpu in gpu_list.iter() {
                let vendor = gpu.vendor().map(str::trim).filter(|s| !s.is_empty());
                let model = gpu.model().map(str::trim).filter(|s| !s.is_empty());
                let name = match (vendor, model) {
                    (Some(vendor), Some(model)) => {
                        if model
                            .to_ascii_lowercase()
                            .contains(&vendor.to_ascii_lowercase())
                        {
                            model.to_string()
                        } else {
                            format!("{vendor} {model}")
                        }
                    }
                    (None, Some(model)) => model.to_string(),
                    (Some(vendor), None) => vendor.to_string(),
                    (None, None) => "Bilinmeyen ekran kartı".to_string(),
                };
                gpus.push(GpuInfo {
                    name,
                    usage_percent: gpu.usage().map(|value| value.clamp(0.0, 100.0)),
                    memory_used_bytes: gpu.used_memory(),
                    memory_total_bytes: gpu.total_memory(),
                });
            }
        }

        // --- Diskler: doluluk + son örneklemeden bu yana okuma/yazma hızı ---
        let mut disks = Vec::new();
        let mut total_read_rate = 0u64;
        let mut total_write_rate = 0u64;
        if let Some(disk_list) = self.disks.as_mut() {
            disk_list.refresh(true);
            for disk in disk_list.iter() {
                let total_bytes = disk.total_space();
                if total_bytes == 0 {
                    continue;
                }
                let available_bytes = disk.available_space();
                let used_bytes = total_bytes.saturating_sub(available_bytes);
                let usage = disk.usage();
                let read_rate = (usage.read_bytes as f64 / elapsed) as u64;
                let write_rate = (usage.written_bytes as f64 / elapsed) as u64;
                total_read_rate = total_read_rate.saturating_add(read_rate);
                total_write_rate = total_write_rate.saturating_add(write_rate);

                let mount_point = disk.mount_point().display().to_string();
                let raw_name = disk.name().to_string_lossy().trim().to_string();
                disks.push(DiskInfo {
                    name: if raw_name.is_empty() {
                        mount_point.clone()
                    } else {
                        raw_name
                    },
                    mount_point,
                    file_system: disk.file_system().to_string_lossy().trim().to_string(),
                    total_bytes,
                    available_bytes,
                    used_bytes,
                    usage_percent: if total_bytes > 0 {
                        (used_bytes as f64 / total_bytes as f64 * 100.0) as f32
                    } else {
                        0.0
                    },
                    read_bytes_per_sec: read_rate,
                    write_bytes_per_sec: write_rate,
                    is_removable: disk.is_removable(),
                });
            }
        }
        // Sistem diski (C:) önce görünsün.
        disks.sort_by_key(|disk| std::cmp::Reverse(disk.total_bytes));

        // --- En yüksek bellek kullanan süreçler ---
        // `sysinfo::Process::cpu_usage()` çekirdek sayısıyla çarpılmış toplam yüzde döndürür;
        // Windows Görev Yöneticisi ile uyumlu olması için mantıksal işlemci sayısına bölünür.
        let core_divisor = (per_core.len().max(1)) as f32;
        let mut processes: Vec<ProcessSummary> = self
            .sys
            .processes()
            .values()
            .map(|process| ProcessSummary {
                pid: process.pid().as_u32(),
                name: process.name().to_string_lossy().trim().to_string(),
                memory_bytes: process.memory(),
                cpu_usage: (process.cpu_usage() / core_divisor).clamp(0.0, 100.0),
            })
            .collect();
        processes.sort_by_key(|process| std::cmp::Reverse(process.memory_bytes));
        processes.truncate(TOP_PROCESS_COUNT);

        LiveMetrics {
            sampled_at: now_unix_ms(),
            cpu_usage,
            per_core,
            memory_used_bytes,
            memory_total_bytes,
            memory_usage_percent,
            gpus,
            disks,
            disk_read_bytes_per_sec: total_read_rate,
            disk_write_bytes_per_sec: total_write_rate,
            process_count: self.sys.processes().len(),
            uptime_seconds: System::uptime().unwrap_or(0),
            top_processes: processes,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_plausible_real_metrics() {
        let mut monitor = Monitor::new().expect("izleyici başlatılmalı");
        // İkinci örnekleme CPU yüzdesi için anlamlı bir delta üretir.
        std::thread::sleep(std::time::Duration::from_millis(250));
        let sample = monitor.sample();

        assert!(sample.cpu_usage >= 0.0 && sample.cpu_usage <= 100.0);
        assert!(!sample.per_core.is_empty());
        assert!(sample.memory_total_bytes > 0);
        assert!(
            sample.memory_used_bytes > 0 && sample.memory_used_bytes <= sample.memory_total_bytes
        );
        assert!(sample.memory_usage_percent > 0.0 && sample.memory_usage_percent <= 100.0);
        assert!(sample.process_count > 0);
        assert!(sample.uptime_seconds > 0);
        assert!(sample.top_processes.len() <= TOP_PROCESS_COUNT);
        assert!(sample
            .top_processes
            .windows(2)
            .all(|p| p[0].memory_bytes >= p[1].memory_bytes));
        assert!(!sample.disks.is_empty(), "en az bir disk bölümü okunmalı");
        for disk in &sample.disks {
            assert!(disk.total_bytes > 0);
            assert!(disk.usage_percent >= 0.0 && disk.usage_percent <= 100.0);
        }
        for gpu in &sample.gpus {
            assert!(!gpu.name.is_empty());
            if let Some(usage) = gpu.usage_percent {
                assert!((0.0..=100.0).contains(&usage));
            }
        }
    }
}
