// WinPilot – arka plan (süreç) yöneticisi iş kuralları.

use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind, Users};

/// Süreç listesini kullanıcı bilgisiyle birlikte tazelemek için kullanılan özellik kümesi.
///
/// `System::refresh_processes` varsayılan olarak kullanıcı (token sahibi) bilgisini toplamaz;
/// bu yüzden `refresh_processes_specifics` ile `with_user` açıkça istenir.
fn process_refresh_kind() -> ProcessRefreshKind {
    ProcessRefreshKind::nothing()
        .with_memory()
        .with_cpu()
        .with_disk_usage()
        .with_exe(UpdateKind::OnlyIfNotSet)
        .with_user(UpdateKind::OnlyIfNotSet)
        .with_tasks()
}

use crate::error::AppError;
use crate::models::processes::ProcessInfo;
use crate::services::db::Db;

/// WinPilot'un güvenlik gereği sonlandırmayı reddettiği süreç adları (küçük harf).
const KERNEL_PROCESSES: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "memory compression",
    "secure system",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "lsaiso.exe",
    "fontdrvhost.exe",
    "dwm.exe",
];

const SECURITY_PROCESSES: &[&str] = &[
    "msmpeng.exe",
    "nissrv.exe",
    "mpdefendercoreservice.exe",
    "securityhealthservice.exe",
    "securityhealthsystray.exe",
    "smartscreen.exe",
];

/// Süreç korunuyorsa gerekçesini döndürür. `parent_pid`, WinPilot'un üst sürecidir.
pub fn protection_reason(
    name: &str,
    pid: u32,
    own_pid: u32,
    parent_pid: Option<u32>,
) -> Option<String> {
    if pid == own_pid || name.eq_ignore_ascii_case("winpilot.exe") {
        return Some("WinPilot'un kendi süreci sonlandırılamaz.".into());
    }
    if pid == 0 || pid == 4 {
        return Some("Windows çekirdek süreci sonlandırılamaz.".into());
    }
    if parent_pid == Some(pid) {
        return Some("WinPilot'u başlatan üst süreç sonlandırılamaz.".into());
    }
    let lower = name.to_ascii_lowercase();
    if KERNEL_PROCESSES.contains(&lower.as_str()) {
        return Some("Kritik Windows sistem süreci sonlandırılamaz.".into());
    }
    if SECURITY_PROCESSES.contains(&lower.as_str()) {
        return Some("Windows güvenlik bileşeni sonlandırılamaz.".into());
    }
    if lower == "svchost.exe" {
        return Some(
            "Windows hizmet işleyicisi (svchost.exe) sonlandırılamaz; hizmetler için Servisler modülünü kullanın."
                .into(),
        );
    }
    None
}

fn status_label(status: sysinfo::ProcessStatus) -> &'static str {
    match status {
        sysinfo::ProcessStatus::Run => "Çalışıyor",
        sysinfo::ProcessStatus::Sleep => "Bekliyor",
        sysinfo::ProcessStatus::Idle => "Boşta",
        _ => "Etkin",
    }
}

/// Süreç kaynağını başlatır ve ilk CPU zaman damgalarını hazırlar.
pub fn init_process_system() -> Result<System, AppError> {
    let mut sys = System::new()
        .map_err(|e| AppError::SystemInfo(format!("Süreç listesi başlatılamadı: {e}")))?;
    sys.refresh_cpu_all();
    sys.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh_kind());
    Ok(sys)
}

/// Çalışan tüm süreçleri gerçek verilerle listeler (en yüksek bellek kullanan önce).
pub fn list_processes(
    system: &mut System,
    own_pid: u32,
    parent_pid: Option<u32>,
) -> Vec<ProcessInfo> {
    if system.cpus().is_empty() {
        system.refresh_cpu_all();
    }
    let core_divisor = (system.cpus().len().max(1)) as f32;
    system.refresh_processes_specifics(ProcessesToUpdate::All, true, process_refresh_kind());
    let users = Users::new_with_refreshed_list().ok();

    let mut processes: Vec<ProcessInfo> = system
        .processes()
        .iter()
        .map(|(pid, process)| {
            let pid_value: u32 = pid.as_u32();
            let name = process.name().to_string_lossy().trim().to_string();
            let parent = process.parent().map(|parent| parent.as_u32());
            let user = process.user_id().and_then(|uid| {
                users
                    .as_ref()
                    .and_then(|users| users.get_user_by_id(uid))
                    .map(|user| user.name().to_string())
            });
            let reason = protection_reason(&name, pid_value, own_pid, parent_pid);
            ProcessInfo {
                pid: pid_value,
                parent_pid: parent,
                name,
                exe_path: process
                    .exe()
                    .map(|path| path.display().to_string())
                    .filter(|path| !path.is_empty()),
                user,
                cpu_usage: (process.cpu_usage() / core_divisor).clamp(0.0, 100.0),
                memory_bytes: process.memory(),
                started_at: process.start_time(),
                status: status_label(process.status()).to_string(),
                is_protected: reason.is_some(),
                protection_reason: reason,
            }
        })
        .collect();

    processes.sort_by(|a, b| {
        b.memory_bytes.cmp(&a.memory_bytes).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });
    processes
}

/// Bir süreci sonlandırır. Korumalı süreçler için her zaman hata döner.
/// Bu işlem geri alınamaz; geçmişe kaydedilir.
pub fn kill_process(
    db: &Db,
    system: &mut System,
    own_pid: u32,
    parent_pid: Option<u32>,
    pid: u32,
) -> Result<String, AppError> {
    system.refresh_processes(
        ProcessesToUpdate::Some(&[sysinfo::Pid::from_u32(pid)]),
        true,
    );

    let target = system
        .process(sysinfo::Pid::from_u32(pid))
        .ok_or_else(|| AppError::NotFound("Süreç bulunamadı; zaten sonlanmış olabilir.".into()))?;

    let name = target.name().to_string_lossy().trim().to_string();
    if let Some(reason) = protection_reason(&name, pid, own_pid, parent_pid) {
        return Err(AppError::Forbidden(reason));
    }

    let success = target.kill();
    if !success {
        let detail = format!(
            "{name} (PID {pid}) sonlandırılamadı: erişim reddedildi. Yönetici izni gerekebilir."
        );
        let _ = db.add_history(
            "background",
            "Süreç sonlandırılamadı",
            &detail,
            false,
            false,
            None,
        );
        return Err(AppError::PermissionDenied);
    }

    let detail = format!("{name} (PID {pid}) sonlandırıldı. Bu işlem geri alınamaz.");
    db.add_history(
        "background",
        &format!("Süreç sonlandırıldı: {name}"),
        &detail,
        true,
        false,
        Some("process_kill"),
    )?;
    Ok(name)
}

/// `Pid::from_u32` yardımcı erişimi (testlerde ve çağrılarda kullanılır).
pub fn pid_from_u32(pid: u32) -> sysinfo::Pid {
    sysinfo::Pid::from_u32(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn critical_processes_are_protected() {
        assert!(protection_reason("System", 4, 100, None).is_some());
        assert!(protection_reason("lsass.exe", 500, 100, None).is_some());
        assert!(protection_reason("MsMpEng.exe", 600, 100, None).is_some());
        assert!(protection_reason("svchost.exe", 700, 100, None).is_some());
        assert!(protection_reason("winpilot.exe", 100, 100, None).is_some());
        assert_eq!(protection_reason("notepad.exe", 900, 100, None), None);
    }

    #[test]
    fn lists_real_processes() {
        let mut system = System::new().expect("süreç kaynağı başlatılmalı");
        let own_pid = std::process::id();
        let processes = list_processes(&mut system, own_pid, None);
        assert!(!processes.is_empty(), "en az bir süreç listelenmeli");
        assert!(processes
            .windows(2)
            .all(|pair| pair[0].memory_bytes >= pair[1].memory_bytes));
        let own = processes
            .iter()
            .find(|p| p.pid == own_pid)
            .expect("kendi sürecimiz listede olmalı");
        assert!(own.is_protected);
        assert!(
            processes
                .iter()
                .any(|process| process.user.as_deref().is_some_and(|user| !user.is_empty())),
            "en az bir sürecin kullanıcı adı okunabilmeli"
        );
    }
}
