// WinPilot – kayıt defteri erişim yardımcıları.
//
// Tüm ayar okuma/yazma işlemleri bu ince katmandan geçer; böylece geri alma
// için saklanan ham veri (tür + baytlar) her yerde aynı biçimde tutulur.

use serde::{Deserialize, Serialize};

/// Ham kayıt defteri değeri: tür kodu (REG_*) ve baytlar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegData {
    pub vtype: u32,
    pub bytes: Vec<u8>,
}

pub const TYPE_SZ: u32 = 1;
pub const TYPE_EXPAND_SZ: u32 = 2;
pub const TYPE_BINARY: u32 = 3;
pub const TYPE_DWORD: u32 = 4;
pub const TYPE_QWORD: u32 = 11;

impl RegData {
    /// 32 bitlik REG_DWORD değeri üretir.
    pub fn dword(value: u32) -> Self {
        Self {
            vtype: TYPE_DWORD,
            bytes: value.to_le_bytes().to_vec(),
        }
    }

    /// Null ile sonlanan UTF-16LE metin (REG_SZ) değeri üretir.
    pub fn sz(text: &str) -> Self {
        let mut bytes: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        bytes.extend_from_slice(&[0, 0]);
        Self {
            vtype: TYPE_SZ,
            bytes,
        }
    }

    /// Ham ikili (REG_BINARY) değer üretir.
    pub fn binary(bytes: impl Into<Vec<u8>>) -> Self {
        Self {
            vtype: TYPE_BINARY,
            bytes: bytes.into(),
        }
    }

    /// Değer bir DWORD ise sayısal karşılığını döndürür.
    pub fn as_dword(&self) -> Option<u32> {
        if self.vtype == TYPE_DWORD && self.bytes.len() >= 4 {
            Some(u32::from_le_bytes([
                self.bytes[0],
                self.bytes[1],
                self.bytes[2],
                self.bytes[3],
            ]))
        } else {
            None
        }
    }

    /// Değer bir QWORD ise sayısal karşılığını döndürür.
    pub fn as_qword(&self) -> Option<u64> {
        if self.vtype == TYPE_QWORD && self.bytes.len() >= 8 {
            let mut raw = [0u8; 8];
            raw.copy_from_slice(&self.bytes[..8]);
            Some(u64::from_le_bytes(raw))
        } else {
            None
        }
    }

    /// Değer bir metin (REG_SZ / REG_EXPAND_SZ) ise UTF-16'dan çözer.
    pub fn as_string(&self) -> Option<String> {
        if self.vtype != TYPE_SZ && self.vtype != TYPE_EXPAND_SZ {
            return None;
        }
        let units: Vec<u16> = self
            .bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .take_while(|unit| *unit != 0)
            .collect();
        Some(String::from_utf16_lossy(&units))
    }

    /// Değeri kullanıcıya gösterilebilecek kısa bir metne çevirir (geçmişte kullanılır).
    pub fn describe(&self) -> String {
        if let Some(value) = self.as_dword() {
            format!("{value} (REG_DWORD)")
        } else if let Some(value) = self.as_string() {
            let trimmed: String = value.chars().take(90).collect();
            format!("\"{trimmed}\"")
        } else if self.vtype == TYPE_BINARY {
            if self.bytes.is_empty() {
                "boş ikili veri".to_string()
            } else {
                format!("ikili veri ({} bayt)", self.bytes.len())
            }
        } else {
            format!("tür {} ({} bayt)", self.vtype, self.bytes.len())
        }
    }
}

#[cfg(windows)]
mod imp {
    use std::borrow::Cow;
    use std::io::ErrorKind;

    use winreg::enums::{
        RegType, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_64KEY,
    };
    use winreg::{RegKey, RegValue};

    use super::*;
    use crate::error::AppError;

    /// README: winreg'in `RegType` enum'u ile kendi sabitlerimiz arasında dönüşüm.
    fn to_reg_type(vtype: u32) -> RegType {
        match vtype {
            TYPE_SZ => RegType::REG_SZ,
            TYPE_EXPAND_SZ => RegType::REG_EXPAND_SZ,
            TYPE_BINARY => RegType::REG_BINARY,
            TYPE_DWORD => RegType::REG_DWORD,
            TYPE_QWORD => RegType::REG_QWORD,
            _ => RegType::REG_NONE,
        }
    }

    fn predef(hive: &str) -> Result<RegKey, AppError> {
        match hive {
            "HKCU" => Ok(RegKey::predef(HKEY_CURRENT_USER)),
            "HKLM" => Ok(RegKey::predef(HKEY_LOCAL_MACHINE)),
            other => Err(AppError::Registry(format!(
                "Bilinmeyen kayıt defteri kökü: {other}"
            ))),
        }
    }

    fn map_error(context: &str, error: std::io::Error) -> AppError {
        if error.raw_os_error() == Some(5) || error.kind() == ErrorKind::PermissionDenied {
            AppError::PermissionDenied
        } else {
            AppError::Registry(format!("{context}: {error}"))
        }
    }

    /// Ham değeri okur. Anahtar veya değer yoksa `Ok(None)` döner.
    pub fn get_raw(hive: &str, path: &str, name: &str) -> Result<Option<RegData>, AppError> {
        let root = predef(hive)?;
        let key = match root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY) {
            Ok(key) => key,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(map_error("Kayıt defteri anahtarı açılamadı", error)),
        };
        match key.get_raw_value(name) {
            Ok(value) => Ok(Some(RegData {
                vtype: value.vtype as u32,
                bytes: value.bytes.into_owned(),
            })),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(map_error("Kayıt defteri değeri okunamadı", error)),
        }
    }

    /// Ham değeri yazar; anahtar yoksa oluşturur.
    pub fn set_raw(hive: &str, path: &str, name: &str, data: &RegData) -> Result<(), AppError> {
        let root = predef(hive)?;
        let (key, _) = root
            .create_subkey_with_flags(path, KEY_READ | KEY_SET_VALUE | KEY_WOW64_64KEY)
            .map_err(|error| map_error("Kayıt defteri anahtarı oluşturulamadı", error))?;
        let value = RegValue {
            bytes: Cow::Borrowed(&data.bytes),
            vtype: to_reg_type(data.vtype),
        };
        key.set_raw_value(name, &value)
            .map_err(|error| map_error("Kayıt defteri değeri yazılamadı", error))
    }

    /// Değeri siler; değer veya anahtar zaten yoksa hata vermez.
    pub fn delete_value(hive: &str, path: &str, name: &str) -> Result<(), AppError> {
        let root = predef(hive)?;
        let key = match root.open_subkey_with_flags(path, KEY_SET_VALUE | KEY_WOW64_64KEY) {
            Ok(key) => key,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(map_error("Kayıt defteri anahtarı açılamadı", error)),
        };
        match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
            Err(error) => Err(map_error("Kayıt defteri değeri silinemedi", error)),
        }
    }

    /// Bir anahtarın tüm değerlerini okur (başlangıç öğelerini listelemek için).
    pub fn enum_values(hive: &str, path: &str) -> Result<Vec<(String, RegData)>, AppError> {
        let root = predef(hive)?;
        let key = match root.open_subkey_with_flags(path, KEY_READ | KEY_WOW64_64KEY) {
            Ok(key) => key,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(map_error("Kayıt defteri anahtarı açılamadı", error)),
        };
        let mut values = Vec::new();
        for entry in key.enum_values() {
            let (name, value) =
                entry.map_err(|error| map_error("Kayıt defteri değeri okunamadı", error))?;
            values.push((
                name,
                RegData {
                    vtype: value.vtype as u32,
                    bytes: value.bytes.into_owned(),
                },
            ));
        }
        Ok(values)
    }

    pub fn get_dword(hive: &str, path: &str, name: &str) -> Option<u32> {
        get_raw(hive, path, name).ok().flatten()?.as_dword()
    }

    pub fn get_string(hive: &str, path: &str, name: &str) -> Option<String> {
        get_raw(hive, path, name).ok().flatten()?.as_string()
    }

    pub fn get_qword(hive: &str, path: &str, name: &str) -> Option<u64> {
        get_raw(hive, path, name).ok().flatten()?.as_qword()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    use crate::error::AppError;

    fn unsupported<T>() -> Result<T, AppError> {
        Err(AppError::Windows(
            "Bu özellik yalnızca Windows'ta desteklenir.".into(),
        ))
    }

    pub fn get_raw(_: &str, _: &str, _: &str) -> Result<Option<RegData>, AppError> {
        unsupported()
    }

    pub fn set_raw(_: &str, _: &str, _: &str, _: &RegData) -> Result<(), AppError> {
        unsupported()
    }

    pub fn delete_value(_: &str, _: &str, _: &str) -> Result<(), AppError> {
        unsupported()
    }

    pub fn enum_values(_: &str, _: &str) -> Result<Vec<(String, RegData)>, AppError> {
        unsupported()
    }

    pub fn get_dword(_: &str, _: &str, _: &str) -> Option<u32> {
        None
    }

    pub fn get_string(_: &str, _: &str, _: &str) -> Option<String> {
        None
    }

    pub fn get_qword(_: &str, _: &str, _: &str) -> Option<u64> {
        None
    }
}

pub use imp::{delete_value, enum_values, get_dword, get_qword, get_raw, get_string, set_raw};

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    const TEST_KEY: &str = r"Software\WinPilot\Test\Verifier";

    #[test]
    fn regdata_accessors() {
        assert_eq!(RegData::dword(1).as_dword(), Some(1));
        assert_eq!(RegData::dword(1).vtype, TYPE_DWORD);
        assert_eq!(RegData::dword(1).as_string(), None);
        let mut utf16: Vec<u8> = "merhaba"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        utf16.extend_from_slice(&[0, 0]);
        let text = RegData {
            vtype: TYPE_SZ,
            bytes: utf16,
        };
        assert_eq!(text.as_string().as_deref(), Some("merhaba"));
        assert_eq!(text.describe(), "\"merhaba\"");
        assert_eq!(RegData::dword(7).describe(), "7 (REG_DWORD)");
    }

    #[test]
    fn raw_roundtrip_in_user_hive() {
        // HKCU altında özel bir test anahtarı kullanılır; test sonunda değerler silinir.
        let data = RegData::dword(2);
        set_raw("HKCU", TEST_KEY, "Flag", &data).expect("değer yazılmalı");
        assert_eq!(
            get_raw("HKCU", TEST_KEY, "Flag").unwrap(),
            Some(data.clone())
        );
        assert_eq!(get_dword("HKCU", TEST_KEY, "Flag"), Some(2));

        let blob = RegData::binary(vec![2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        set_raw("HKCU", TEST_KEY, "Approved", &blob).expect("ikili değer yazılmalı");
        assert_eq!(get_raw("HKCU", TEST_KEY, "Approved").unwrap(), Some(blob));

        let listed = enum_values("HKCU", TEST_KEY).expect("değerler listelenmeli");
        assert!(listed.iter().any(|(name, _)| name == "Flag"));
        assert!(listed.iter().any(|(name, _)| name == "Approved"));

        delete_value("HKCU", TEST_KEY, "Flag").unwrap();
        delete_value("HKCU", TEST_KEY, "Approved").unwrap();
        assert_eq!(get_raw("HKCU", TEST_KEY, "Flag").unwrap(), None);
        // Olmayan değeri silmek hata vermez.
        delete_value("HKCU", TEST_KEY, "Flag").unwrap();
        assert_eq!(get_raw("HKCU", TEST_KEY, "Yok").unwrap(), None);
    }
}
