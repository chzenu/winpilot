// WinPilot – başlangıç (startup) yöneticisi.
//
// Kayıt defteri Run anahtarları ve Başlangıç klasörlerindeki öğeleri listeler.
// Devre dışı bırakma, Task Manager'ın kullandığı `StartupApproved` ikili
// değerini yazmaktadır; hiçbir dosya veya kayıt defteri girdisi silinmez.

use crate::error::AppError;
use crate::models::startup::{StartupEntry, StartupToggleResult};
use crate::platform::registry::{self, RegData};
use crate::services::changes;
use crate::services::db::Db;
use crate::util::now_unix;

fn is_elevated() -> bool {
    crate::platform::is_process_elevated()
}

struct Scope {
    key: &'static str,
    hive: &'static str,
    run_path: &'static str,
    approved_path: &'static str,
    location: &'static str,
    source: &'static str,
    requires_admin: bool,
}

const SCOPES: &[Scope] = &[
    Scope {
        key: "run:hkcu",
        hive: "HKCU",
        run_path: r"Software\Microsoft\Windows\CurrentVersion\Run",
        approved_path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        location: "Kayıt defteri · Geçerli kullanıcı (Run)",
        source: "registry",
        requires_admin: false,
    },
    Scope {
        key: "run:hklm",
        hive: "HKLM",
        run_path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
        approved_path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
        location: "Kayıt defteri · Tüm kullanıcılar (Run)",
        source: "registry",
        requires_admin: true,
    },
    Scope {
        key: "run32:hklm",
        hive: "HKLM",
        run_path: r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run",
        approved_path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run32",
        location: "Kayıt defteri · Tüm kullanıcılar (32 bit Run)",
        source: "registry32",
        requires_admin: true,
    },
    Scope {
        key: "folder:user",
        hive: "HKCU",
        run_path: "",
        approved_path: r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        location: "Başlangıç klasörü · Geçerli kullanıcı",
        source: "folder",
        requires_admin: false,
    },
    Scope {
        key: "folder:common",
        hive: "HKLM",
        run_path: "",
        approved_path: r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\StartupFolder",
        location: "Başlangıç klasörü · Tüm kullanıcılar",
        source: "folder",
        requires_admin: true,
    },
];

/// Windows Başlangıç Onayı ikili değerine göre öğe etkin mi?
/// İlk baytın en düşük biti 1 ise devre dışıdır (02 = etkin, 03 = devre dışı).
fn approved_enabled(blob: Option<&RegData>) -> bool {
    match blob.and_then(|data| data.bytes.first()) {
        Some(first) => first & 1 == 0,
        None => true,
    }
}

/// Başlangıç klasörünün yolu (kullanıcı veya tüm kullanıcılar).
fn startup_folder(scope_key: &str) -> Option<std::path::PathBuf> {
    let base = match scope_key {
        "folder:user" => std::env::var_os("APPDATA")?,
        "folder:common" => std::env::var_os("ProgramData")?,
        _ => return None,
    };
    Some(
        std::path::PathBuf::from(base)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Startup"),
    )
}

/// Onaylı ve korumasız başlangıç kayıt defteri hedeflerinden biri mi?
///
/// Yedek/DB kaynaklı yazmalarda yalnızca yol değil, hedefin kaynak öğesi de denetlenir:
/// Windows Güvenlik (Defender) bileşenlerine ait onay değerleri allowlist dışında kalır.
pub fn allows_registry_target(hive: &str, path: &str, name: &str) -> bool {
    let valid_name = !name.trim().is_empty()
        && name.len() <= 260
        && !name.contains('\0')
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..");
    if !valid_name || startup_protection_reason(name, "").is_some() {
        return false;
    }
    let Some(scope) = SCOPES.iter().find(|scope| {
        scope.hive.eq_ignore_ascii_case(hive) && scope.approved_path.eq_ignore_ascii_case(path)
    }) else {
        return false;
    };

    let command = if scope.source == "folder" {
        startup_folder(scope.key)
            .map(|dir| dir.join(name))
            .filter(|path| path.is_file())
            .map(|path| path.display().to_string())
            .unwrap_or_default()
    } else {
        registry::get_raw(scope.hive, scope.run_path, name)
            .ok()
            .flatten()
            .and_then(|data| data.as_string().or_else(|| Some(data.describe())))
            .unwrap_or_default()
    };

    startup_protection_reason(name, &command).is_none()
}

/// Dosya adından uzantıyı atarak okunur bir ad üretir.
fn display_name(file_name: &str) -> String {
    std::path::Path::new(file_name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(file_name)
        .to_string()
}

/// Windows Güvenlik / Defender başlangıç öğelerini korur.
fn startup_protection_reason(name: &str, command: &str) -> Option<String> {
    let lower_name = name.to_ascii_lowercase();
    let lower_cmd = command.to_ascii_lowercase();
    if lower_name == "securityhealth"
        || lower_name == "windowsdefender"
        || lower_cmd.contains("securityhealthsystray.exe")
        || lower_cmd.contains("msascuil.exe")
    {
        return Some(
            "Windows Güvenlik (Defender) sistem tepsisi bileşeni güvenlik ilkeleri gereği devre dışı bırakılamaz."
                .into(),
        );
    }
    None
}

/// Başlangıç öğesi kimliğini (`<scope.key>:<name>`) değer adında `:` bulunsa bile güvenle ayrıştırır.
fn parse_startup_id(id: &str) -> Result<(&'static Scope, &str), AppError> {
    for scope in SCOPES {
        if let Some(rest) = id.strip_prefix(scope.key) {
            if let Some(name) = rest.strip_prefix(':') {
                if name.trim().is_empty() {
                    return Err(AppError::InvalidOperation(
                        "Başlangıç öğesi adı boş olamaz.".into(),
                    ));
                }
                return Ok((scope, name));
            }
        }
    }
    Err(AppError::NotFound(
        "Başlangıç öğesi kapsamı bulunamadı.".into(),
    ))
}

/// Öğenin gerçek kaynakta (Run anahtarı veya Başlangıç klasörü) var olduğunu doğrular ve komutunu döndürür.
fn verify_entry_exists(scope: &Scope, name: &str) -> Result<String, AppError> {
    if scope.source == "folder" {
        let dir = startup_folder(scope.key)
            .ok_or_else(|| AppError::NotFound("Başlangıç klasörü bulunamadı.".into()))?;
        let candidate = dir.join(name);
        if name.contains('/') || name.contains('\\') || name.contains("..") || !candidate.is_file()
        {
            return Err(AppError::NotFound(
                "Başlangıç klasörü öğesi bulunamadı; kaldırılmış olabilir.".into(),
            ));
        }
        Ok(candidate.display().to_string())
    } else {
        let raw = registry::get_raw(scope.hive, scope.run_path, name)?.ok_or_else(|| {
            AppError::NotFound(
                "Başlangıç kayıt defteri öğesi bulunamadı; kaldırılmış olabilir.".into(),
            )
        })?;
        Ok(raw
            .as_string()
            .filter(|text| !text.trim().is_empty())
            .unwrap_or_else(|| raw.describe()))
    }
}

/// Windows açılışında otomatik başlayan tüm öğeleri gerçek kaynaklardan okur.
pub fn list_startup() -> Result<Vec<StartupEntry>, AppError> {
    let mut entries = Vec::new();

    for scope in SCOPES {
        if scope.source == "folder" {
            let Some(dir) = startup_folder(scope.key) else {
                continue;
            };
            let Ok(dir_entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for item in dir_entries.flatten() {
                let path = item.path();
                if !path.is_file() {
                    continue;
                }
                let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
                    continue;
                };
                if file_name.eq_ignore_ascii_case("desktop.ini") {
                    continue;
                }
                let blob = registry::get_raw(scope.hive, scope.approved_path, file_name)
                    .ok()
                    .flatten();
                let command = path.display().to_string();
                let clean_name = display_name(file_name);
                let reason = startup_protection_reason(&clean_name, &command);
                entries.push(StartupEntry {
                    id: format!("{}:{}", scope.key, file_name),
                    name: clean_name,
                    command,
                    location: scope.location.to_string(),
                    source: scope.source.to_string(),
                    enabled: approved_enabled(blob.as_ref()),
                    requires_admin: scope.requires_admin,
                    is_protected: reason.is_some(),
                    protection_reason: reason,
                });
            }
        } else {
            for (name, data) in registry::enum_values(scope.hive, scope.run_path)? {
                if name.trim().is_empty() {
                    continue;
                }
                let command = data
                    .as_string()
                    .filter(|text| !text.trim().is_empty())
                    .unwrap_or_else(|| data.describe());
                let blob = registry::get_raw(scope.hive, scope.approved_path, &name)
                    .ok()
                    .flatten();
                let reason = startup_protection_reason(&name, &command);
                entries.push(StartupEntry {
                    id: format!("{}:{}", scope.key, name),
                    name,
                    command,
                    location: scope.location.to_string(),
                    source: scope.source.to_string(),
                    enabled: approved_enabled(blob.as_ref()),
                    requires_admin: scope.requires_admin,
                    is_protected: reason.is_some(),
                    protection_reason: reason,
                });
            }
        }
    }

    entries.sort_by(|a, b| {
        a.location.cmp(&b.location).then_with(|| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        })
    });
    Ok(entries)
}

/// Öğeyi Windows açılışında etkinleştirir veya devre dışı bırakır.
/// Dosya/girdi silinmez; yalnızca Başlangıç Onayı durumu değişir ve geri alınabilir.
pub fn set_startup_enabled(
    db: &Db,
    id: &str,
    enabled: bool,
) -> Result<StartupToggleResult, AppError> {
    let (scope, name) = parse_startup_id(id)?;
    let command = verify_entry_exists(scope, name)?;

    if !enabled {
        if let Some(reason) = startup_protection_reason(name, &command) {
            return Err(AppError::Forbidden(reason));
        }
    }

    if scope.requires_admin && !is_elevated() {
        return Err(AppError::PermissionDenied);
    }

    // Zaten istenen durumdaysa yeni FILETIME yazıp gereksiz değişiklik kaydı üretme.
    let current_blob = registry::get_raw(scope.hive, scope.approved_path, name)?;
    if approved_enabled(current_blob.as_ref()) == enabled {
        return Ok(StartupToggleResult {
            id: id.to_string(),
            enabled,
            changed: false,
        });
    }

    let blob: Vec<u8> = if enabled {
        // 02 00 00 00 + 8 bayt sıfır = Windows'un "etkin" işareti.
        vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
    } else {
        // 03 00 00 00 + FILETIME = Windows'un "devre dışı" işareti.
        let file_time = (now_unix().max(0) as u64 + 11_644_473_600) * 10_000_000;
        let mut bytes = vec![0x03, 0, 0, 0];
        bytes.extend_from_slice(&file_time.to_le_bytes());
        bytes
    };

    let item_name = if scope.source == "folder" {
        display_name(name)
    } else {
        name.to_string()
    };
    let title = format!(
        "Başlangıç öğesi {}: {item_name}",
        if enabled {
            "açıldı"
        } else {
            "devre dışı bırakıldı"
        }
    );
    let description = format!(
        "{} — {}. Dosya veya girdi silinmedi; yalnızca Başlangıç Onayı durumu değiştirildi.",
        scope.location,
        if enabled {
            "Windows açılışında çalışacak"
        } else {
            "Windows açılışında çalışmayacak"
        }
    );

    let changed = changes::apply_registry(
        db,
        &title,
        &description,
        scope.hive,
        scope.approved_path,
        name,
        Some(RegData::binary(blob)),
    )?
    .is_some();

    if changed {
        db.add_history("startup", &title, &description, true, true, Some("startup"))?;
    }

    Ok(StartupToggleResult {
        id: id.to_string(),
        enabled,
        changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approved_blob_semantics() {
        let enabled = RegData::binary(vec![0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        let disabled = RegData::binary(vec![0x03, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(approved_enabled(Some(&enabled)));
        assert!(!approved_enabled(Some(&disabled)));
        assert!(
            approved_enabled(None),
            "kayıt yoksa Windows varsayılanı etkindir"
        );
    }

    #[test]
    fn parses_ids_with_colons_and_protects_defender() {
        let (scope, name) = parse_startup_id("run:hkcu:App:Updater:v2").expect("ayrıştırılmalı");
        assert_eq!(scope.key, "run:hkcu");
        assert_eq!(name, "App:Updater:v2");
        assert!(parse_startup_id("run:hkcu:   ").is_err());
        assert!(parse_startup_id("unknown:foo").is_err());

        assert!(startup_protection_reason(
            "SecurityHealth",
            r"C:\Windows\system32\SecurityHealthSystray.exe"
        )
        .is_some());
        assert!(startup_protection_reason("Discord", r"C:\Discord\Update.exe").is_none());
        assert!(!allows_registry_target(
            "HKCU",
            r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run",
            "SecurityHealth",
        ));
        assert!(!allows_registry_target(
            "HKLM",
            r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
            "AnyName",
        ));
    }

    #[test]
    fn lists_real_startup_entries_without_error() {
        let entries = list_startup().expect("başlangıç öğeleri okunmalı");
        for entry in &entries {
            assert!(!entry.id.is_empty());
            assert!(!entry.name.is_empty());
            assert!(entry.id.contains(':'));
            assert!(SCOPES
                .iter()
                .any(|scope| entry.id.starts_with(&format!("{}:", scope.key))));
        }
    }
}
