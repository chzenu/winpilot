// WinPilot – işletim sistemine özgü (Win32) yardımcılar.
//
// Windows dışı ortamlarda derleme yapılabilmesi için burada platformdan
// bağımsız bir yüzey sunulur; gerçek uygulama yalnızca Windows'ta çalışır.

pub mod power;
pub mod registry;
pub mod services;

/// Kayıt defterinden okunan, kullanıcıya gösterilebilir Windows sürüm bilgisi.
#[derive(Debug, Clone)]
pub struct WindowsVersion {
    /// Ürün adı, örn. "Windows 11 Pro".
    pub product_name: String,
    /// Sürüm adı, örn. "23H2".
    pub display_version: String,
    /// Derleme numarası, örn. "22631.4317".
    pub build: String,
}

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::{
    broadcast_setting_change, is_process_elevated, show_error_dialog, windows_version,
};

#[cfg(not(windows))]
pub fn is_process_elevated() -> bool {
    false
}

#[cfg(not(windows))]
pub fn windows_version() -> Option<WindowsVersion> {
    None
}

#[cfg(not(windows))]
pub fn broadcast_setting_change() {}

#[cfg(not(windows))]
pub fn show_error_dialog(title: &str, message: &str) {
    eprintln!("{title}: {message}");
}
