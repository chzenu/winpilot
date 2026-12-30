// WinPilot – Windows güç planı (enerji şeması) işlemleri.

use serde::Serialize;

use crate::error::AppError;

/// Windows'un yerleşik "Nihai performans" güç planının GUID'i.
pub const ULTIMATE_PERFORMANCE_GUID: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
/// Windows'un yerleşik "Yüksek performans" güç planının GUID'i.
pub const HIGH_PERFORMANCE_GUID: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
/// Windows'un yerleşik "Dengeli" güç planının GUID'i.
pub const BALANCED_GUID: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlan {
    pub guid: String,
    pub name: String,
    pub active: bool,
}

#[cfg(windows)]
mod imp {
    use std::ptr;

    use windows_sys::Win32::Foundation::{
        LocalFree, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS,
    };
    use windows_sys::Win32::System::Power::{
        PowerEnumerate, PowerGetActiveScheme, PowerReadFriendlyName, PowerSetActiveScheme,
        ACCESS_SCHEME,
    };
    use windows_sys::Win32::System::Registry::HKEY_LOCAL_MACHINE;

    use super::*;

    /// `windows-sys` GUID yapısını "xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx" biçimine çevirir.
    fn guid_to_string(guid: &windows_sys::core::GUID) -> String {
        let d4 = &guid.data4;
        format!(
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            guid.data1,
            guid.data2,
            guid.data3,
            d4[0],
            d4[1],
            d4[2],
            d4[3],
            d4[4],
            d4[5],
            d4[6],
            d4[7]
        )
    }

    /// Metin biçimindeki GUID'i `windows-sys` yapısına çevirir.
    pub fn parse_guid(text: &str) -> Option<windows_sys::core::GUID> {
        let parts: Vec<&str> = text.trim().split('-').collect();
        if parts.len() != 5
            || parts[0].len() != 8
            || parts[1].len() != 4
            || parts[2].len() != 4
            || parts[3].len() != 4
            || parts[4].len() != 12
        {
            return None;
        }
        let data1 = u32::from_str_radix(parts[0], 16).ok()?;
        let data2 = u16::from_str_radix(parts[1], 16).ok()?;
        let data3 = u16::from_str_radix(parts[2], 16).ok()?;
        let tail = format!("{}{}", parts[3], parts[4]);
        let raw = hex_bytes(&tail)?;
        let mut data4 = [0u8; 8];
        data4.copy_from_slice(&raw);
        Some(windows_sys::core::GUID {
            data1,
            data2,
            data3,
            data4,
        })
    }

    fn hex_bytes(text: &str) -> Option<Vec<u8>> {
        if text.len() % 2 != 0 {
            return None;
        }
        (0..text.len())
            .step_by(2)
            .map(|index| u8::from_str_radix(&text[index..index + 2], 16).ok())
            .collect()
    }

    /// Etkin güç planının GUID'ini metin olarak döndürür.
    pub fn active_guid() -> Result<String, AppError> {
        // SAFETY: `PowerGetActiveScheme` başarılı olduğunda `LocalAlloc` ile ayrılmış
        // bir GUID işaretçisi döndürür; kopyaladıktan sonra `LocalFree` ile serbest bırakılır.
        unsafe {
            let mut raw: *mut windows_sys::core::GUID = ptr::null_mut();
            let status = PowerGetActiveScheme(ptr::null_mut(), &mut raw);
            if status != ERROR_SUCCESS || raw.is_null() {
                return Err(AppError::Windows(format!(
                    "Etkin güç planı okunamadı (kod {status})"
                )));
            }
            let guid = *raw;
            LocalFree(raw as *mut core::ffi::c_void);
            Ok(guid_to_string(&guid))
        }
    }

    /// Bir güç planının görünen adını okur.
    fn friendly_name(guid: &windows_sys::core::GUID) -> Option<String> {
        let mut size: u32 = 0;
        // SAFETY: Önce gereken boyut öğrenilir, ardından yeterli tamponla tekrar çağrılır.
        unsafe {
            let mut probe = PowerReadFriendlyName(
                ptr::null_mut(),
                guid,
                ptr::null(),
                ptr::null(),
                ptr::null_mut(),
                &mut size,
            );
            if probe == ERROR_SUCCESS && size == 0 {
                return None;
            }
            if probe != ERROR_MORE_DATA && probe != ERROR_SUCCESS {
                return None;
            }
            loop {
                let mut buffer = vec![0u8; size as usize];
                probe = PowerReadFriendlyName(
                    ptr::null_mut(),
                    guid,
                    ptr::null(),
                    ptr::null(),
                    buffer.as_mut_ptr(),
                    &mut size,
                );
                if probe == ERROR_MORE_DATA {
                    continue;
                }
                if probe != ERROR_SUCCESS {
                    return None;
                }
                let units: Vec<u16> = buffer
                    .chunks_exact(2)
                    .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
                    .take_while(|unit| *unit != 0)
                    .collect();
                let name = String::from_utf16_lossy(&units).trim().to_string();
                return if name.is_empty() { None } else { Some(name) };
            }
        }
    }

    /// Sistemde tanımlı tüm güç planlarını etkinlik durumuyla birlikte listeler.
    pub fn list_power_plans() -> Result<Vec<PowerPlan>, AppError> {
        let active = active_guid().ok();
        let mut plans = Vec::new();
        let mut index: u32 = 0;
        loop {
            let mut guid = windows_sys::core::GUID {
                data1: 0,
                data2: 0,
                data3: 0,
                data4: [0; 8],
            };
            let mut size = std::mem::size_of::<windows_sys::core::GUID>() as u32;
            // SAFETY: `guid` ve `size` geçerli bellek; `PowerEnumerate` tamponun boyutunu günceller.
            let status = unsafe {
                PowerEnumerate(
                    HKEY_LOCAL_MACHINE,
                    ptr::null_mut(),
                    ptr::null(),
                    ACCESS_SCHEME,
                    index,
                    &mut guid as *mut windows_sys::core::GUID as *mut u8,
                    &mut size,
                )
            };
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            if status != ERROR_SUCCESS {
                if plans.is_empty() {
                    return Err(AppError::Windows(format!(
                        "Güç planları listelenemedi (kod {status})"
                    )));
                }
                break;
            }
            let text = guid_to_string(&guid);
            let name = friendly_name(&guid).unwrap_or_else(|| text.clone());
            plans.push(PowerPlan {
                active: active.as_deref() == Some(text.as_str()),
                guid: text,
                name,
            });
            index += 1;
        }
        Ok(plans)
    }

    /// Etkin güç planını değiştirir.
    pub fn set_active(guid_text: &str) -> Result<(), AppError> {
        let guid = parse_guid(guid_text)
            .ok_or_else(|| AppError::InvalidOperation("Geçersiz güç planı kimliği.".into()))?;
        // SAFETY: `guid` yerel bir değişkendir ve çağrı süresince geçerlidir.
        let status = unsafe { PowerSetActiveScheme(ptr::null_mut(), &guid) };
        if status != ERROR_SUCCESS {
            return Err(AppError::Windows(format!(
                "Güç planı değiştirilemedi (kod {status})"
            )));
        }
        Ok(())
    }

    /// Etkin güç planının görünen adını döndürür (bulunamazsa GUID).
    pub fn active_plan_name() -> Result<(String, String), AppError> {
        let guid = active_guid()?;
        let name = parse_guid(&guid)
            .and_then(|parsed| friendly_name(&parsed))
            .unwrap_or_else(|| guid.clone());
        Ok((guid, name))
    }

    /// Verilen GUID'li planın görünen adını döndürür (yoksa `None`).
    pub fn plan_name(guid_text: &str) -> Option<String> {
        parse_guid(guid_text).and_then(|guid| friendly_name(&guid))
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;

    pub fn active_guid() -> Result<String, AppError> {
        Err(AppError::Windows("Yalnızca Windows'ta desteklenir.".into()))
    }
    pub fn list_power_plans() -> Result<Vec<PowerPlan>, AppError> {
        Err(AppError::Windows("Yalnızca Windows'ta desteklenir.".into()))
    }
    pub fn set_active(_: &str) -> Result<(), AppError> {
        Err(AppError::Windows("Yalnızca Windows'ta desteklenir.".into()))
    }
    pub fn active_plan_name() -> Result<(String, String), AppError> {
        Err(AppError::Windows("Yalnızca Windows'ta desteklenir.".into()))
    }
    pub fn plan_name(_: &str) -> Option<String> {
        None
    }
}

pub use imp::{active_guid, active_plan_name, list_power_plans, plan_name, set_active};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn parses_and_formats_guid_roundtrip() {
        let parsed = imp::parse_guid(HIGH_PERFORMANCE_GUID).expect("GUID çözülmeli");
        // Biçimlendirme testi için tekrar metne çevirmek üzere set_active üzerinden değil,
        // doğrudan alanları doğrularız.
        assert_eq!(parsed.data1, 0x8c5e7fda);
        assert_eq!(parsed.data4[0], 0x9a);
        assert!(imp::parse_guid("gecersiz").is_none());
    }

    #[test]
    fn lists_real_power_plans() {
        let plans = list_power_plans().expect("güç planları listelenmeli");
        assert!(!plans.is_empty(), "en az bir güç planı olmalı");
        assert!(
            plans.iter().filter(|p| p.active).count() <= 1,
            "en fazla bir etkin plan olmalı"
        );
        assert!(plans.iter().all(|p| !p.name.trim().is_empty()));
    }
}
