// WinPilot – servis yöneticisi iş kuralları.
//
// Win32'den gelen ham servis kayıtlarını kullanıcıya gösterilecek modele çevirir,
// kritik/güvenlik servislerini koruma altına alır ve değişiklikleri kaydeder.

use crate::error::AppError;
use crate::models::services::{ServiceInfo, ServiceRunResult, ServiceStartTypeResult};
use crate::platform;
use crate::platform::services as winservices;
use crate::services::changes;
use crate::services::db::Db;

/// Windows'un açılması ve çalışması için zorunlu çekirdek servisler (küçük harf).
const PROTECTED_CORE: &[&str] = &[
    "dcomlaunch",
    "rpcss",
    "rpceptmapper",
    "power",
    "plugplay",
    "brokerinfrastructure",
    "systemeventsbroker",
    "eventlog",
    "schedule",
    "profsvc",
    "usermanager",
    "samss",
    "lsm",
    "gpsvc",
    "cryptsvc",
    "staterepository",
    "nsi",
    "winmgmt",
    "keyiso",
    "appinfo",
];

/// Windows Güvenlik / Defender bileşenleri: asla durdurulamaz veya devre dışı bırakılamaz.
const PROTECTED_SECURITY: &[&str] = &[
    "windefend",
    "wdnissvc",
    "wdfilter",
    "wdboot",
    "mdcore",
    "sense",
    "securityhealthservice",
    "wscsvc",
    "mpssvc",
    "mpsdrv",
    "bfe",
    "webthreatdefsvc",
    "webthreatdefusersvc",
];

/// Windows Update bileşenleri: güncelleme güvenliği gereği korunur.
const PROTECTED_UPDATE: &[&str] = &[
    "wuauserv",
    "bits",
    "usosvc",
    "waasmedicsvc",
    "trustedinstaller",
    "dosvc",
];

/// Kullanıcı oturumu başına oluşturulan servis örneklerinin (`ad_17a4e3` gibi) taban adını döndürür.
fn normalize_service_name(lower: &str) -> &str {
    if let Some((base, suffix)) = lower.rsplit_once('_') {
        if !base.is_empty() && suffix.len() >= 4 && suffix.chars().all(|c| c.is_ascii_hexdigit()) {
            return base;
        }
    }
    lower
}

/// Servis adı korumalıysa gerekçesini döndürür.
fn protected_reason(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    let key = normalize_service_name(lower.as_str());
    if PROTECTED_CORE.contains(&key) {
        Some("Windows'un açılması ve çalışması için zorunlu sistem servisi.")
    } else if PROTECTED_SECURITY.contains(&key) {
        Some("Windows Güvenlik / Defender bileşeni; güvenlik gereği korunur.")
    } else if PROTECTED_UPDATE.contains(&key) {
        Some("Windows Update bileşeni; güncelleme güvenliği gereği korunur.")
    } else {
        None
    }
}

fn state_key(code: u32) -> &'static str {
    match code {
        1 => "stopped",
        2 => "starting",
        3 => "stopping",
        4 => "running",
        5 => "paused",
        6 => "pausing",
        7 => "resuming",
        _ => "unknown",
    }
}

fn map_record(record: winservices::ServiceRecord) -> ServiceInfo {
    let reason = protected_reason(&record.name);
    let start_type = record
        .start_type
        .map(changes::start_type_key)
        .unwrap_or("unknown")
        .to_string();
    ServiceInfo {
        name: record.name,
        display_name: record.display_name,
        description: record.description,
        state: state_key(record.state_code).to_string(),
        start_type,
        pid: record.pid,
        binary_path: record.binary_path,
        account: record.account,
        is_critical: reason.is_some(),
        protection_reason: reason.map(str::to_string),
    }
}

/// Sistemdeki tüm Win32 servislerini listeler (görünen ada göre sıralı).
pub fn list_services() -> Result<Vec<ServiceInfo>, AppError> {
    let mut services: Vec<ServiceInfo> = winservices::enumerate()?
        .into_iter()
        .map(map_record)
        .collect();
    services.sort_by(|a, b| {
        a.display_name
            .to_ascii_lowercase()
            .cmp(&b.display_name.to_ascii_lowercase())
    });
    Ok(services)
}

/// Servisin korumalı olup olmadığını doğrular; korumalıysa açıklayıcı hata döner.
pub fn ensure_editable(service: &str) -> Result<(), AppError> {
    match protected_reason(service) {
        Some(reason) => Err(AppError::Forbidden(format!(
            "'{service}' servisi korumalıdır ve değiştirilemez. {reason}"
        ))),
        None => Ok(()),
    }
}

fn require_admin() -> Result<(), AppError> {
    if platform::is_process_elevated() {
        Ok(())
    } else {
        Err(AppError::PermissionDenied)
    }
}

/// Servisin başlangıç türünü değiştirir ("auto" | "manual" | "disabled").
pub fn set_start_type(
    db: &Db,
    service: &str,
    start_type: &str,
) -> Result<ServiceStartTypeResult, AppError> {
    if !matches!(start_type, "auto" | "manual" | "disabled") {
        return Err(AppError::InvalidOperation(
            "Geçersiz başlangıç türü. 'auto', 'manual' veya 'disabled' olmalı.".into(),
        ));
    }
    ensure_editable(service)?;
    require_admin()?;

    let code = changes::parse_start_type_key(start_type)?;
    let label = changes::start_type_label(start_type);
    let title = format!("Servis başlangıç türü: {service}");
    let description = format!(
        "Başlangıç türü '{label}' olarak değiştirildi. Önceki tür geri alma için saklandı."
    );
    let changed =
        changes::apply_service_start_type(db, &title, &description, service, code)?.is_some();
    if changed {
        db.add_history(
            "service",
            &title,
            &description,
            true,
            true,
            Some("service_start_type"),
        )?;
    }
    Ok(ServiceStartTypeResult {
        service: service.to_string(),
        start_type: start_type.to_string(),
        changed,
    })
}

/// Çalışan bir servisi durdurur ya da durmuş servisi başlatır.
/// Bu işlem geri alınamaz; kullanıcıya onay kutusunda açıkça belirtilir.
pub fn set_running(db: &Db, service: &str, running: bool) -> Result<ServiceRunResult, AppError> {
    ensure_editable(service)?;
    require_admin()?;

    if running {
        winservices::start(service)?;
    } else {
        winservices::stop(service)?;
    }

    let title = if running {
        format!("Servis başlatıldı: {service}")
    } else {
        format!("Servis durduruldu: {service}")
    };
    db.add_history(
        "service",
        &title,
        "Servis durumu değiştirildi (geri alınamaz işlem).",
        true,
        false,
        None,
    )?;
    Ok(ServiceRunResult {
        service: service.to_string(),
        running,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_core_security_update_and_per_user_services() {
        assert!(ensure_editable("WinDefend").is_err());
        assert!(ensure_editable("wuauserv").is_err());
        assert!(ensure_editable("RpcSs").is_err());
        assert!(ensure_editable("webthreatdefusersvc_17a4e3").is_err());
        assert!(ensure_editable("Spooler").is_ok());
    }
}
