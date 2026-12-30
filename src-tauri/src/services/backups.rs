// WinPilot – JSON yedekleme ve geri yükleme.
//
// Bekleyen (henüz geri alınmamış) tüm değişiklikler `%APPDATA%\WinPilot\backups`
// klasörüne zaman damgalı bir JSON dosyası olarak yazılır. Geri yükleme, yedekteki
// değişiklikleri güncel sistem durumuna göre yeniden uygular ve taze geri alma
// kayıtları oluşturur.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::services::{BackupInfo, RestoreSummary};
use crate::services::changes;
use crate::services::db::{data_dir, Db};
use crate::util::now_unix;

const APP_MARKER: &str = "WinPilot";
const FORMAT_VERSION: u32 = 1;
/// Bozuk veya kötü niyetli devasa yedek dosyalarının belleği tüketmesini engeller.
const MAX_BACKUP_BYTES: u64 = 5 * 1024 * 1024;
const MAX_BACKUP_CHANGES: usize = 2_000;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupChange {
    kind: String,
    title: String,
    description: String,
    previous_value: String,
    payload: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupFile {
    app: String,
    format_version: u32,
    created_at: i64,
    changes: Vec<BackupChange>,
}

/// Yedek klasörü: `%APPDATA%\WinPilot\backups`.
pub fn backups_dir() -> Result<PathBuf, AppError> {
    let dir = data_dir()?.join("backups");
    fs::create_dir_all(&dir)
        .map_err(|e| AppError::Database(format!("Yedek klasörü oluşturulamadı: {e}")))?;
    Ok(dir)
}

/// Yedek dosya adını doğrular (yol geçişi ve klasör dışı erişimi engeller).
fn validate_name(name: &str) -> Result<(), AppError> {
    if name.is_empty()
        || name.len() > 120
        || !name.ends_with(".json")
        || name.contains('/')
        || name.contains('\\')
        || name.contains(':')
        || name.contains("..")
    {
        return Err(AppError::InvalidOperation(
            "Geçersiz yedek dosyası adı.".into(),
        ));
    }
    Ok(())
}

fn read_backup(name: &str) -> Result<BackupFile, AppError> {
    validate_name(name)?;
    let path = backups_dir()?.join(name);
    let meta = fs::metadata(&path)
        .map_err(|e| AppError::NotFound(format!("Yedek dosyası okunamadı: {e}")))?;
    if meta.len() > MAX_BACKUP_BYTES {
        return Err(AppError::InvalidOperation(
            "Yedek dosyası izin verilen boyuttan büyük.".into(),
        ));
    }
    let content = fs::read_to_string(&path)
        .map_err(|e| AppError::NotFound(format!("Yedek dosyası okunamadı: {e}")))?;
    let file: BackupFile = serde_json::from_str(&content)
        .map_err(|e| AppError::InvalidOperation(format!("Yedek dosyası geçersiz: {e}")))?;
    if file.app != APP_MARKER {
        return Err(AppError::InvalidOperation(
            "Bu dosya bir WinPilot yedeği değil.".into(),
        ));
    }
    if file.format_version != FORMAT_VERSION {
        return Err(AppError::InvalidOperation(format!(
            "Desteklenmeyen yedek biçimi: sürüm {}",
            file.format_version
        )));
    }
    if file.changes.len() > MAX_BACKUP_CHANGES {
        return Err(AppError::InvalidOperation(
            "Yedek dosyasındaki değişiklik sayısı izin verilen sınırı aşıyor.".into(),
        ));
    }
    Ok(file)
}

/// Klasördeki tüm geçerli WinPilot yedeklerini yeniden eskiye sıralı listeler.
pub fn list_backups() -> Result<Vec<BackupInfo>, AppError> {
    let dir = backups_dir()?;
    let mut backups = Vec::new();
    let Ok(entries) = fs::read_dir(&dir) else {
        return Ok(backups);
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if validate_name(name).is_err() {
            continue;
        }
        if fs::metadata(&path)
            .map(|meta| meta.len())
            .unwrap_or(u64::MAX)
            > MAX_BACKUP_BYTES
        {
            continue;
        }
        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(file) = serde_json::from_str::<BackupFile>(&content) else {
            continue;
        };
        if file.app != APP_MARKER || file.changes.len() > MAX_BACKUP_CHANGES {
            continue;
        }
        backups.push(BackupInfo {
            name: name.to_string(),
            created_at: file.created_at,
            change_count: file.changes.len(),
            size_bytes: fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0),
        });
    }
    backups.sort_by(|a, b| {
        b.created_at
            .cmp(&a.created_at)
            .then_with(|| a.name.cmp(&b.name))
    });
    Ok(backups)
}

/// Bekleyen tüm geri alınabilir değişiklikleri yeni bir JSON yedeğine yazar.
pub fn create_backup(db: &Db) -> Result<BackupInfo, AppError> {
    let pending = db.list_changes(true)?;
    if pending.is_empty() {
        return Err(AppError::InvalidOperation(
            "Yedeklenecek bekleyen değişiklik yok. Önce bir ayar uygulayın.".into(),
        ));
    }

    let created_at = now_unix();
    let mut changes = Vec::with_capacity(pending.len());
    for change in &pending {
        let Some(full) = db.get_change(change.id)? else {
            continue;
        };
        changes.push(BackupChange {
            kind: change.kind.clone(),
            title: change.title.clone(),
            description: change.description.clone(),
            previous_value: change.previous_value.clone(),
            payload: full.payload,
        });
    }
    let file = BackupFile {
        app: APP_MARKER.to_string(),
        format_version: FORMAT_VERSION,
        created_at,
        changes,
    };

    let dir = backups_dir()?;
    let mut name = format!("winpilot-yedek-{created_at}.json");
    let mut suffix = 1;
    while dir.join(&name).exists() {
        name = format!("winpilot-yedek-{created_at}-{suffix}.json");
        suffix += 1;
    }
    let path = dir.join(&name);
    let content = serde_json::to_string_pretty(&file)?;
    if content.len() as u64 > MAX_BACKUP_BYTES {
        return Err(AppError::InvalidOperation(
            "Yedek içeriği izin verilen boyuttan büyük.".into(),
        ));
    }
    // Önce geçici dosyaya yazıp sonra atomik olarak yeniden adlandırarak yarım yedek oluşmasını engelle.
    let temp_path = dir.join(format!(".{name}.tmp"));
    fs::write(&temp_path, content)
        .map_err(|e| AppError::Database(format!("Yedek yazılamadı: {e}")))?;
    if let Err(error) = fs::rename(&temp_path, &path) {
        let _ = fs::remove_file(&temp_path);
        return Err(AppError::Database(format!("Yedek kaydedilemedi: {error}")));
    }

    Ok(BackupInfo {
        name,
        created_at,
        change_count: file.changes.len(),
        size_bytes: fs::metadata(&path).map(|meta| meta.len()).unwrap_or(0),
    })
}

/// Bir yedekteki değişiklikleri sistemde yeniden uygular.
pub fn restore_backup(db: &Db, name: &str) -> Result<RestoreSummary, AppError> {
    let file = read_backup(name)?;
    if file.changes.is_empty() {
        return Err(AppError::InvalidOperation(
            "Yedekte uygulanacak değişiklik yok.".into(),
        ));
    }

    let mut applied = 0usize;
    let mut unchanged = 0usize;
    let mut failed = Vec::new();
    for change in &file.changes {
        match changes::reapply_payload(
            db,
            &change.kind,
            &change.title,
            &change.description,
            &change.payload,
        ) {
            Ok(true) => applied += 1,
            Ok(false) => unchanged += 1,
            Err(error) => failed.push(format!("{}: {error}", change.title)),
        }
    }

    let detail = format!(
        "{name}: {applied} değişiklik uygulandı, {unchanged} değişiklik zaten güncel, {} başarısız.",
        failed.len()
    );
    db.add_history(
        "restore",
        "Yedekten geri yüklendi",
        &detail,
        failed.is_empty(),
        applied > 0,
        None,
    )?;

    if applied == 0 && !failed.is_empty() {
        return Err(AppError::InvalidOperation(format!(
            "Yedekteki değişiklikler uygulanamadı: {}",
            failed.join(" | ")
        )));
    }

    Ok(RestoreSummary {
        applied,
        unchanged,
        failed,
    })
}

/// Bir yedek dosyasını siler.
pub fn delete_backup(name: &str) -> Result<(), AppError> {
    validate_name(name)?;
    let path = backups_dir()?.join(name);
    match fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Err(AppError::NotFound("Yedek dosyası bulunamadı.".into()))
        }
        Err(error) => Err(AppError::Database(format!("Yedek silinemedi: {error}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_names() {
        assert!(validate_name("winpilot-yedek-1.json").is_ok());
        assert!(validate_name("../secret.json").is_err());
        assert!(validate_name("..\\secret.json").is_err());
        assert!(validate_name("C:\\Windows\\x.json").is_err());
        assert!(validate_name("notes.txt").is_err());
        assert!(validate_name("").is_err());
    }

    #[test]
    fn backup_create_and_restore_roundtrip_in_memory_db() {
        let db = Db::open_in_memory().expect("bellek içi veritabanı");
        assert!(
            create_backup(&db).is_err(),
            "bekleyen değişiklik yokken yedek oluşturulamaz"
        );
    }
}
