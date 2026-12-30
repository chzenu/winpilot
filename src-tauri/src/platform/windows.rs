// WinPilot – Windows'a özgü yardımcılar.

use std::ffi::c_void;
use std::mem::size_of;
use std::ptr;

use windows_sys::Win32::Foundation::{CloseHandle, HWND};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MessageBoxW, SendMessageTimeoutW, HWND_BROADCAST, MB_ICONERROR, MB_OK, SMTO_ABORTIFHUNG,
    WM_SETTINGCHANGE,
};
use winreg::enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY};
use winreg::RegKey;

use super::WindowsVersion;

/// Windows 11'in ilk derleme numarası. Bu derlemeden itibaren ürün adı
/// kayıt defterinde hâlâ "Windows 10 ..." olarak yazılıdır.
const FIRST_WINDOWS_11_BUILD: u32 = 22000;

const CURRENT_VERSION_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

/// Mevcut sürecin yükseltilmiş (yönetici) belirteçle çalışıp çalışmadığını döndürür.
///
/// `TokenElevation.TokenIsElevated` alanı 0'dan farklıysa süreç UAC ile
/// yükseltilmiştir. Bu, kullanıcının yönetici grubunda olmasından bağımsızdır.
pub fn is_process_elevated() -> bool {
    // SAFETY: Tüm işaretçiler geçerli, yerel değişkenleri işaret eder ve
    // tanıtıcılar kapsam sonunda kapatılır.
    unsafe {
        let mut token = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }

        let mut elevation = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut returned_size: u32 = 0;

        let ok = GetTokenInformation(
            token,
            TokenElevation,
            &mut elevation as *mut TOKEN_ELEVATION as *mut c_void,
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned_size,
        );

        CloseHandle(token);

        ok != 0 && elevation.TokenIsElevated != 0
    }
}

/// Windows sürümünü kayıt defterindeki `CurrentVersion` anahtarından okur.
///
/// Okuma başarısız olursa `None` döner; çağıran taraf `sysinfo` değerlerine geri düşer.
pub fn windows_version() -> Option<WindowsVersion> {
    let key = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey_with_flags(CURRENT_VERSION_KEY, KEY_READ | KEY_WOW64_64KEY)
        .ok()?;

    let product_name = read_string(&key, "ProductName")?;
    let build_number = read_string(&key, "CurrentBuildNumber")
        .or_else(|| read_string(&key, "CurrentBuild"))
        .unwrap_or_else(|| "Bilinmiyor".to_string());

    // "UBR" (Update Build Revision) isteğe bağlıdır; yoksa yalnızca derleme numarası kullanılır.
    let build = match key.get_value::<u32, _>("UBR").ok() {
        Some(revision) => format!("{build_number}.{revision}"),
        None => build_number.clone(),
    };

    let display_version = read_string(&key, "DisplayVersion")
        .or_else(|| read_string(&key, "ReleaseId"))
        .unwrap_or_else(|| "Bilinmiyor".to_string());

    // Windows 11, kayıt defterinde hâlâ "Windows 10 ..." adıyla görünür.
    let product_name = match build_number.parse::<u32>() {
        Ok(number)
            if number >= FIRST_WINDOWS_11_BUILD && product_name.starts_with("Windows 10") =>
        {
            product_name.replacen("Windows 10", "Windows 11", 1)
        }
        _ => product_name,
    };

    Some(WindowsVersion {
        product_name,
        display_version,
        build,
    })
}

/// Kayıt defterinden boş olmayan bir metin değeri okur.
fn read_string(key: &RegKey, name: &str) -> Option<String> {
    let value: String = key.get_value(name).ok()?;
    let trimmed = value.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Konsolsuz masaüstü ikilisinde başlangıç hatası oluşursa yerel hata penceresi gösterir.
pub fn show_error_dialog(title: &str, message: &str) {
    let wide_title = to_wide(title);
    let wide_msg = to_wide(message);
    // SAFETY: Her iki işaretçi de geçerli, null ile sonlanan UTF-16 yerel dizilerdir.
    unsafe {
        MessageBoxW(
            ptr::null_mut(),
            wide_msg.as_ptr(),
            wide_title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Masaüstü/kabuk ayar değişikliklerini asılı pencereleri beklemeden Windows'a bildirir.
pub fn broadcast_setting_change() {
    for topic in ["ImmersiveColorSet", "WindowMetrics"] {
        let wide = to_wide(topic);
        let mut result: usize = 0;
        // SAFETY: `HWND_BROADCAST` sistem sabiti, `wide` null sonlu geçerli UTF-16 dizisi,
        // `SMTO_ABORTIFHUNG` yanıt vermeyen pencerelerde 150 ms içinde döner.
        unsafe {
            SendMessageTimeoutW(
                HWND_BROADCAST as HWND,
                WM_SETTINGCHANGE,
                0,
                wide.as_ptr() as isize,
                SMTO_ABORTIFHUNG,
                150,
                &mut result,
            );
        }
    }
}
