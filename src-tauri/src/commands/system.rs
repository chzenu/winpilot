// WinPilot – sistem bilgisi komutları.

use sysinfo::{ProcessesToUpdate, System};
use tauri::AppHandle;

use crate::error::AppError;
use crate::models::system::SystemInfo;
use crate::platform;

/// Windows'tan gerçek sistem bilgilerini toplar.
///
/// İşlem listesinin taranması (süreç sayısı için) birkaç milisaniye
/// sürebildiğinden bu iş bloklayıcı bir görev havuzunda çalıştırılır ve
/// arayüz donmaz.
#[tauri::command]
pub async fn get_system_info(app: AppHandle) -> Result<SystemInfo, AppError> {
    let app_version = app.package_info().version.to_string();

    tokio::task::spawn_blocking(move || collect_system_info(app_version))
        .await
        .map_err(|e| AppError::Unexpected(e.to_string()))?
}

fn collect_system_info(app_version: String) -> Result<SystemInfo, AppError> {
    let mut sys = System::new()
        .map_err(|e| AppError::SystemInfo(format!("Sistem bilgisi kaynağı başlatılamadı: {e}")))?;

    // CPU markası için işlemci listesini yenile.
    sys.refresh_cpu_all();
    // Bellek miktarı için bellek bilgisini yenile.
    sys.refresh_memory();

    let cpu_model = sys
        .cpus()
        .first()
        .map(|cpu| cpu.brand().trim().to_string())
        .filter(|brand| !brand.is_empty())
        .ok_or_else(|| AppError::SystemInfo("İşlemci modeli okunamadı".into()))?;

    let cpu_logical_cores = sys.cpus().len();
    if cpu_logical_cores == 0 {
        return Err(AppError::SystemInfo(
            "Mantıksal işlemci sayısı okunamadı".into(),
        ));
    }

    // Fiziksel çekirdek sayısı bazı sanal makinelerde raporlanmayabilir;
    // bu durumda mantıksal çekirdek sayısına düşülür.
    let cpu_physical_cores = System::physical_core_count().unwrap_or(cpu_logical_cores);

    let total_memory_bytes = sys.total_memory();
    if total_memory_bytes == 0 {
        return Err(AppError::SystemInfo(
            "Toplam bellek miktarı okunamadı".into(),
        ));
    }

    // Süreç sayısı: yalnızca sayım için listeyi tara.
    let process_count = sys.refresh_processes(ProcessesToUpdate::All, true);
    if process_count == 0 {
        return Err(AppError::SystemInfo(
            "Çalışan süreçler listelenemedi".into(),
        ));
    }

    let hostname = System::host_name()
        .ok()
        .filter(|name| !name.trim().is_empty())
        .ok_or_else(|| AppError::SystemInfo("Bilgisayar adı okunamadı".into()))?;

    // Öncelik: kayıt defterindeki doğru ürün adı, sürüm adı ve derleme numarası.
    // Okunamazsa `sysinfo` değerlerine düşülür; böylece alanlar boş kalmaz.
    let registry_version = platform::windows_version();

    let os_name = registry_version
        .as_ref()
        .map(|version| version.product_name.clone())
        .or_else(|| {
            // Uzun ad (örn. "Windows 10 Pro") alınamazsa kısa ada ("Windows") düşülür.
            System::long_os_version()
                .ok()
                .filter(|name| !name.trim().is_empty())
                .or_else(|| System::name().ok().filter(|name| !name.trim().is_empty()))
        })
        .ok_or_else(|| AppError::SystemInfo("İşletim sistemi adı okunamadı".into()))?;

    let fallback_version = || System::os_version().unwrap_or_else(|_| "Bilinmiyor".into());

    let os_version = registry_version
        .as_ref()
        .map(|version| version.display_version.clone())
        .unwrap_or_else(fallback_version);

    let os_build = registry_version
        .as_ref()
        .map(|version| version.build.clone())
        .unwrap_or_else(fallback_version);

    let arch = System::cpu_arch();

    let current_user = std::env::var("USERNAME")
        .ok()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "Bilinmiyor".into());

    Ok(SystemInfo {
        app_version,
        hostname,
        os_name,
        os_version,
        os_build,
        arch,
        cpu_model,
        cpu_physical_cores,
        cpu_logical_cores,
        total_memory_bytes,
        current_user,
        is_elevated: platform::is_process_elevated(),
        process_count,
    })
}

#[cfg(test)]
mod tests {
    use super::collect_system_info;

    /// Gerçek sistemden toplanan bilgilerin tutarlı ve boş olmadığını doğrular.
    #[test]
    fn collects_consistent_real_system_info() {
        let info =
            collect_system_info("0.0.0-test".to_string()).expect("sistem bilgisi toplanmalı");

        assert_eq!(info.app_version, "0.0.0-test");
        assert!(
            !info.hostname.trim().is_empty(),
            "bilgisayar adı boş olmamalı"
        );
        assert!(
            !info.os_name.trim().is_empty(),
            "işletim sistemi adı boş olmamalı"
        );
        assert!(
            !info.os_version.trim().is_empty(),
            "işletim sistemi sürümü boş olmamalı"
        );
        assert!(
            info.os_build.starts_with(|c: char| c.is_ascii_digit()),
            "derleme numarası rakamla başlamalı"
        );
        #[cfg(windows)]
        assert!(
            info.os_name.starts_with("Windows"),
            "ürün adı Windows ile başlamalı"
        );
        assert!(
            !info.cpu_model.trim().is_empty(),
            "işlemci modeli boş olmamalı"
        );
        assert!(
            !info.current_user.trim().is_empty(),
            "kullanıcı adı boş olmamalı"
        );
        assert!(
            info.cpu_logical_cores > 0,
            "en az bir mantıksal işlemci olmalı"
        );
        assert!(
            info.cpu_physical_cores > 0 && info.cpu_physical_cores <= info.cpu_logical_cores,
            "fiziksel çekirdek sayısı 1 ile mantıksal çekirdek sayısı arasında olmalı"
        );
        // Sağlıklı bir Windows kurulumunda toplam bellek en az 512 MB'dır.
        assert!(
            info.total_memory_bytes >= 512 * 1024 * 1024,
            "toplam bellek makul olmalı"
        );
        assert!(info.process_count > 0, "en az bir süreç çalışıyor olmalı");
    }
}
