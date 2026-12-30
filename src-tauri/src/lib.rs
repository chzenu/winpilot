// WinPilot – kütüphane giriş noktası.
//
// Modül yapısı:
//   commands/  -> frontend'in çağırdığı Tauri komutları
//   models/    -> IPC veri modelleri (TypeScript tipleriyle eşleşir)
//   platform/  -> Win32'ye özgü düşük seviyeli yardımcılar
//   services/  -> iş kuralları, veritabanı, değişiklik motoru, yedekleme
//   error.rs   -> ortak hata türü

pub mod commands;
pub mod error;
pub mod models;
pub mod platform;
pub mod services;
pub mod util;

use std::sync::{Arc, Mutex};

use sysinfo::{ProcessesToUpdate, System};
use tauri::Manager;

use services::db::Db;
use services::monitor::Monitor;

/// Tüm komutların paylaştığı uygulama durumu.
pub struct AppState {
    pub db: Arc<Db>,
    pub monitor: Arc<Mutex<Monitor>>,
    pub process_system: Arc<Mutex<System>>,
    pub own_pid: u32,
    pub parent_pid: Option<u32>,
}

/// WinPilot'u başlatan üst sürecin PID'i (sonlandırılması engellenir).
fn own_parent_pid(own_pid: u32) -> Option<u32> {
    let mut system = System::new().ok()?;
    let pid = sysinfo::Pid::from_u32(own_pid);
    system.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    system
        .process(pid)
        .and_then(|process| process.parent())
        .map(|parent| parent.as_u32())
}

fn build_state() -> Result<AppState, error::AppError> {
    let db = Db::open_default()?;
    let monitor = Monitor::new()?;
    let process_system = services::processes::init_process_system()?;
    let own_pid = std::process::id();
    Ok(AppState {
        db: Arc::new(db),
        monitor: Arc::new(Mutex::new(monitor)),
        process_system: Arc::new(Mutex::new(process_system)),
        own_pid,
        parent_pid: own_parent_pid(own_pid),
    })
}

/// Tauri uygulamasını başlatır.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = match build_state() {
        Ok(state) => state,
        Err(error) => {
            platform::show_error_dialog(
                "WinPilot Başlatılamadı",
                &format!("Uygulama bileşenleri başlatılırken bir hata oluştu:\n\n{error}"),
            );
            return;
        }
    };

    if let Err(error) = tauri::Builder::default()
        .setup(move |app| {
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::system::get_system_info,
            commands::monitor::get_live_metrics,
            commands::processes::list_processes,
            commands::processes::kill_process,
            commands::startup::list_startup,
            commands::startup::set_startup_enabled,
            commands::services::list_services,
            commands::services::set_service_start_type,
            commands::services::set_service_running,
            commands::tweaks::list_tweaks,
            commands::tweaks::set_tweak,
            commands::tweaks::apply_optimization,
            commands::tweaks::get_gaming_status,
            commands::tweaks::set_gaming_mode,
            commands::tweaks::list_power_plans,
            commands::tweaks::set_power_plan,
            commands::restore::get_history,
            commands::restore::list_changes,
            commands::restore::undo_change,
            commands::restore::undo_all_changes,
            commands::restore::list_backups,
            commands::restore::create_backup,
            commands::restore::restore_backup,
            commands::restore::delete_backup,
        ])
        .run(tauri::generate_context!())
    {
        platform::show_error_dialog(
            "WinPilot Kritik Hata",
            &format!("Masaüstü penceresi çalıştırılamadı:\n\n{error}\n\nWebView2 Çalışma Zamanı'nın kurulu olduğundan emin olun."),
        );
    }
}
