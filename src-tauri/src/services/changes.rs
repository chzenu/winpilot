// WinPilot – geri alınabilir sistem değişiklikleri motoru.
//
// Her yazma işlemi öncesi mevcut değer okunur, yeni değerle birlikte `changes`
// tablosuna kaydedilir. `undo` bu kaydı kullanarak sistem durumunu geri döndürür;
// yedekten geri yükleme ise aynı yükü yeniden uygular.

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::platform::power;
use crate::platform::registry::{self, RegData};
use crate::platform::services as winservices;
use crate::services::db::Db;
use crate::services::{startup, tweaks};

pub const KIND_REGISTRY: &str = "registry_value";
pub const KIND_POWER_PLAN: &str = "power_plan";
pub const KIND_SERVICE_START: &str = "service_start_type";

/// İzin verilen kayıt defteri değerinin bayt cinsinden üst sınırı.
const MAX_REG_VALUE_BYTES: usize = 16 * 1024;

fn ensure_allowed_registry_target(hive: &str, path: &str, name: &str) -> Result<(), AppError> {
    let own_app_key = hive.eq_ignore_ascii_case("HKCU")
        && path.to_ascii_lowercase().starts_with(r"software\winpilot\")
        && !name.trim().is_empty()
        && name.len() <= 260
        && !name.contains('\0');
    if own_app_key
        || tweaks::allows_registry_target(hive, path, name)
        || startup::allows_registry_target(hive, path, name)
    {
        Ok(())
    } else {
        Err(AppError::Forbidden(
            "Bu kayıt defteri konumu WinPilot'un izin verdiği ayar kapsamı dışında.".into(),
        ))
    }
}

fn ensure_valid_reg_value(data: Option<&RegData>) -> Result<(), AppError> {
    if let Some(data) = data {
        if data.bytes.len() > MAX_REG_VALUE_BYTES {
            return Err(AppError::InvalidOperation(
                "Ayar değeri izin verilen boyuttan büyük.".into(),
            ));
        }
        if !matches!(data.vtype, 1 | 2 | 3 | 4 | 11) {
            return Err(AppError::InvalidOperation(
                "Desteklenmeyen kayıt defteri değer türü.".into(),
            ));
        }
    }
    Ok(())
}

/* ------------------------------------------------------------------ */
/*  Yük (payload) yapıları                                             */
/* ------------------------------------------------------------------ */

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryPayload {
    pub hive: String,
    pub path: String,
    pub name: String,
    /// Değişiklikten önce değer var mıydı?
    pub existed: bool,
    /// Önceki ham değer (varsa). Geri almada bu yazılır; yoksa değer silinir.
    pub previous: Option<RegData>,
    /// Uygulanacak yeni değer; `None` ise değer silinir.
    pub new: Option<RegData>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PowerPlanPayload {
    pub previous_guid: String,
    pub previous_name: String,
    pub new_guid: String,
    pub new_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStartPayload {
    pub service: String,
    pub previous_start_type: String,
    pub new_start_type: String,
}

/* ------------------------------------------------------------------ */
/*  Hedef anahtarları                                                  */
/* ------------------------------------------------------------------ */

fn registry_target_key(hive: &str, path: &str, name: &str) -> String {
    format!(
        "reg:{}:{}:{}",
        hive.to_ascii_uppercase(),
        path.to_ascii_lowercase(),
        name.to_ascii_lowercase()
    )
}

const POWER_TARGET_KEY: &str = "power:active_scheme";

fn service_target_key(service: &str) -> String {
    format!("svc:{}", service.to_ascii_lowercase())
}

/// Etkin bir güç planı değişikliği kaydı varsa, başlangıçtaki (WinPilot öncesi) planın GUID'ini döndürür.
pub fn pending_power_plan_baseline(db: &Db) -> Option<String> {
    let pending = db.find_pending_by_target(POWER_TARGET_KEY).ok().flatten()?;
    let payload: PowerPlanPayload = parse_payload(&pending.payload).ok()?;
    Some(payload.previous_guid)
}

/* ------------------------------------------------------------------ */
/*  Kayıt defteri değişikliği                                          */
/* ------------------------------------------------------------------ */

/// Kayıt defteri değerini yeni hâline getirir (veya `None` ise siler) ve geri
/// alınabilir bir değişiklik kaydı oluşturur. Değer zaten hedef durumdaysa
/// hiçbir şey yapmaz ve `Ok(None)` döner.
pub fn apply_registry(
    db: &Db,
    title: &str,
    description: &str,
    hive: &str,
    path: &str,
    name: &str,
    new: Option<RegData>,
) -> Result<Option<i64>, AppError> {
    ensure_allowed_registry_target(hive, path, name)?;
    ensure_valid_reg_value(new.as_ref())?;
    let previous = registry::get_raw(hive, path, name)?;
    ensure_valid_reg_value(previous.as_ref())?;

    if previous == new {
        return Ok(None);
    }

    match &new {
        Some(data) => registry::set_raw(hive, path, name, data)?,
        None => registry::delete_value(hive, path, name)?,
    }

    let target_key = registry_target_key(hive, path, name);
    if let Some(existing) = db.find_pending_by_target(&target_key)? {
        if let Ok(old_payload) = parse_payload::<RegistryPayload>(&existing.payload) {
            let baseline = if old_payload.existed {
                old_payload.previous.clone()
            } else {
                None
            };
            if baseline == new {
                // Kullanıcı ayarı elle WinPilot öncesi başlangıç durumuna döndürdü;
                // çakışan bekleyen kayıt bırakmak yerine mevcut kaydı kapatıyoruz.
                db.mark_change_undone(existing.record.id)?;
                return Ok(Some(existing.record.id));
            }
            let merged = RegistryPayload {
                hive: hive.to_string(),
                path: path.to_string(),
                name: name.to_string(),
                existed: old_payload.existed,
                previous: old_payload.previous,
                new,
            };
            db.update_pending_change(
                existing.record.id,
                title,
                description,
                &serde_json::to_string(&merged)?,
            )?;
            return Ok(Some(existing.record.id));
        }
    }

    let previous_value = previous
        .as_ref()
        .map(RegData::describe)
        .unwrap_or_else(|| "Değer yok (Windows varsayılanı)".to_string());
    let payload = RegistryPayload {
        hive: hive.to_string(),
        path: path.to_string(),
        name: name.to_string(),
        existed: previous.is_some(),
        previous,
        new,
    };

    let id = db.add_change_with_target(
        None,
        KIND_REGISTRY,
        Some(&target_key),
        title,
        description,
        true,
        &previous_value,
        &serde_json::to_string(&payload)?,
    )?;
    Ok(Some(id))
}

/* ------------------------------------------------------------------ */
/*  Güç planı değişikliği                                              */
/* ------------------------------------------------------------------ */

/// Etkin güç planını değiştirir ve geri alınabilir kayıt oluşturur.
pub fn apply_power_plan(
    db: &Db,
    title: &str,
    description: &str,
    new_guid: &str,
) -> Result<Option<i64>, AppError> {
    let new_name = power::plan_name(new_guid)
        .ok_or_else(|| AppError::NotFound("Güç planı bulunamadı.".into()))?;
    let (previous_guid, previous_name) = power::active_plan_name()?;
    if previous_guid.eq_ignore_ascii_case(new_guid) {
        return Ok(None);
    }

    power::set_active(new_guid)?;

    if let Some(existing) = db.find_pending_by_target(POWER_TARGET_KEY)? {
        if let Ok(old_payload) = parse_payload::<PowerPlanPayload>(&existing.payload) {
            if old_payload.previous_guid.eq_ignore_ascii_case(new_guid) {
                db.mark_change_undone(existing.record.id)?;
                return Ok(Some(existing.record.id));
            }
            let merged = PowerPlanPayload {
                previous_guid: old_payload.previous_guid,
                previous_name: old_payload.previous_name,
                new_guid: new_guid.to_string(),
                new_name,
            };
            db.update_pending_change(
                existing.record.id,
                title,
                description,
                &serde_json::to_string(&merged)?,
            )?;
            return Ok(Some(existing.record.id));
        }
    }

    let payload = PowerPlanPayload {
        previous_guid,
        previous_name: previous_name.clone(),
        new_guid: new_guid.to_string(),
        new_name,
    };
    let id = db.add_change_with_target(
        None,
        KIND_POWER_PLAN,
        Some(POWER_TARGET_KEY),
        title,
        description,
        true,
        &previous_name,
        &serde_json::to_string(&payload)?,
    )?;
    Ok(Some(id))
}

/* ------------------------------------------------------------------ */
/*  Servis başlangıç türü değişikliği                                  */
/* ------------------------------------------------------------------ */

/// Servis başlangıç türünü değiştirir ve geri alınabilir kayıt oluşturur.
///
/// Kritik/güvenlik servisleri için çağıran taraf `services::ensure_editable`
/// kontrolünü önceden yapmalıdır.
pub fn apply_service_start_type(
    db: &Db,
    title: &str,
    description: &str,
    service: &str,
    new_code: u32,
) -> Result<Option<i64>, AppError> {
    let previous_code = winservices::query_start_type(service)?;
    if previous_code == new_code {
        return Ok(None);
    }

    winservices::change_start_type(service, new_code)?;

    let previous_key = start_type_key(previous_code);
    let new_key = start_type_key(new_code);
    let target_key = service_target_key(service);

    if let Some(existing) = db.find_pending_by_target(&target_key)? {
        if let Ok(old_payload) = parse_payload::<ServiceStartPayload>(&existing.payload) {
            if old_payload.previous_start_type == new_key {
                db.mark_change_undone(existing.record.id)?;
                return Ok(Some(existing.record.id));
            }
            let merged = ServiceStartPayload {
                service: service.to_string(),
                previous_start_type: old_payload.previous_start_type,
                new_start_type: new_key.to_string(),
            };
            db.update_pending_change(
                existing.record.id,
                title,
                description,
                &serde_json::to_string(&merged)?,
            )?;
            return Ok(Some(existing.record.id));
        }
    }

    let payload = ServiceStartPayload {
        service: service.to_string(),
        previous_start_type: previous_key.to_string(),
        new_start_type: new_key.to_string(),
    };
    let id = db.add_change_with_target(
        None,
        KIND_SERVICE_START,
        Some(&target_key),
        title,
        description,
        true,
        &start_type_label(previous_key),
        &serde_json::to_string(&payload)?,
    )?;
    Ok(Some(id))
}

/// Servis başlangıç türü kodunu kalıcı anahtara çevirir.
pub fn start_type_key(code: u32) -> &'static str {
    match code {
        winservices::START_AUTO => "auto",
        winservices::START_MANUAL => "manual",
        winservices::START_DISABLED => "disabled",
        0 | 1 => "system",
        _ => "unknown",
    }
}

/// Kalıcı anahtarı Win32 başlangıç türü koduna çevirir.
pub fn parse_start_type_key(key: &str) -> Result<u32, AppError> {
    match key {
        "auto" => Ok(winservices::START_AUTO),
        "manual" => Ok(winservices::START_MANUAL),
        "disabled" => Ok(winservices::START_DISABLED),
        other => Err(AppError::InvalidOperation(format!(
            "Bilinmeyen başlangıç türü: {other}"
        ))),
    }
}

/// Başlangıç türünün Türkçe etiketi.
pub fn start_type_label(key: &str) -> String {
    match key {
        "auto" => "Otomatik".to_string(),
        "manual" => "Elle".to_string(),
        "disabled" => "Devre dışı".to_string(),
        "system" => "Sistem".to_string(),
        other => other.to_string(),
    }
}

/* ------------------------------------------------------------------ */
/*  Geri alma                                                          */
/* ------------------------------------------------------------------ */

fn parse_payload<T: for<'de> Deserialize<'de>>(payload: &str) -> Result<T, AppError> {
    serde_json::from_str(payload)
        .map_err(|e| AppError::Database(format!("Değişiklik kaydı okunamadı: {e}")))
}

/// Kayıtlı bir değişikliği sistemde geri alır.
pub fn undo_change(db: &Db, id: i64) -> Result<(), AppError> {
    let Some(item) = db.get_change(id)? else {
        return Err(AppError::NotFound("Değişiklik kaydı bulunamadı.".into()));
    };
    if item.record.undone {
        return Err(AppError::InvalidOperation(
            "Bu değişiklik zaten geri alınmış.".into(),
        ));
    }
    if !item.record.undoable {
        return Err(AppError::InvalidOperation(
            "Bu değişiklik geri alınamaz.".into(),
        ));
    }

    let outcome = revert_payload(&item.record.kind, &item.payload);
    match outcome {
        Ok(()) => {
            db.mark_change_undone(id)?;
            db.add_history(
                "restore",
                "Değişiklik geri alındı",
                &item.record.title,
                true,
                false,
                None,
            )?;
            Ok(())
        }
        Err(error) => {
            let detail = format!("{}: {error}", item.record.title);
            let _ = db.add_history(
                "restore",
                "Geri alma başarısız",
                &detail,
                false,
                false,
                None,
            );
            Err(error)
        }
    }
}

fn revert_payload(kind: &str, payload: &str) -> Result<(), AppError> {
    match kind {
        KIND_REGISTRY => {
            let p: RegistryPayload = parse_payload(payload)?;
            ensure_allowed_registry_target(&p.hive, &p.path, &p.name)?;
            ensure_valid_reg_value(p.previous.as_ref())?;
            match (&p.previous, p.existed) {
                (Some(previous), true) => registry::set_raw(&p.hive, &p.path, &p.name, previous),
                _ => registry::delete_value(&p.hive, &p.path, &p.name),
            }
        }
        KIND_POWER_PLAN => {
            let p: PowerPlanPayload = parse_payload(payload)?;
            power::plan_name(&p.previous_guid).ok_or_else(|| {
                AppError::NotFound("Önceki güç planı bu sistemde tanımlı değil.".into())
            })?;
            let current = power::active_guid()?;
            if !current.eq_ignore_ascii_case(&p.previous_guid) {
                power::set_active(&p.previous_guid)?;
            }
            Ok(())
        }
        KIND_SERVICE_START => {
            let p: ServiceStartPayload = parse_payload(payload)?;
            crate::services::services::ensure_editable(&p.service)?;
            let code = parse_start_type_key(&p.previous_start_type)?;
            winservices::change_start_type(&p.service, code)
        }
        other => Err(AppError::InvalidOperation(format!(
            "Bu değişiklik türü geri alınamıyor: {other}"
        ))),
    }
}

/// Tüm bekleyen (henüz geri alınmamış) değişiklikleri en yeniden eskiye doğru geri alır.
pub fn undo_all(db: &Db) -> crate::models::services::UndoSummary {
    let pending = match db.list_changes(true) {
        Ok(list) => list,
        Err(error) => {
            return crate::models::services::UndoSummary {
                undone: 0,
                failed: vec![error.to_string()],
            };
        }
    };

    let mut undone = 0usize;
    let mut failed = Vec::new();
    for change in pending {
        match undo_change(db, change.id) {
            Ok(()) => undone += 1,
            Err(error) => failed.push(format!("{}: {error}", change.title)),
        }
    }

    if undone > 0 || !failed.is_empty() {
        let detail = if failed.is_empty() {
            format!("{undone} değişiklik geri alındı.")
        } else {
            format!(
                "{undone} değişiklik geri alındı, {} başarısız.",
                failed.len()
            )
        };
        let _ = db.add_history(
            "restore",
            "Toplu geri alma",
            &detail,
            failed.is_empty(),
            false,
            None,
        );
    }

    crate::models::services::UndoSummary { undone, failed }
}

/* ------------------------------------------------------------------ */
/*  Yedekten yeniden uygulama                                          */
/* ------------------------------------------------------------------ */

/// Bir yedekteki değişiklik yükünü sistemde yeniden uygular ve güncel duruma
/// göre taze bir geri alınabilir kayıt oluşturur.
/// Sistemde bir değişiklik yapıldıysa `Ok(true)` döner.
pub fn reapply_payload(
    db: &Db,
    kind: &str,
    title: &str,
    description: &str,
    payload: &str,
) -> Result<bool, AppError> {
    match kind {
        KIND_REGISTRY => {
            let p: RegistryPayload = parse_payload(payload)?;
            Ok(apply_registry(
                db,
                &format!("{title} (yedekten)"),
                description,
                &p.hive,
                &p.path,
                &p.name,
                p.new,
            )?
            .is_some())
        }
        KIND_POWER_PLAN => {
            let p: PowerPlanPayload = parse_payload(payload)?;
            Ok(
                apply_power_plan(db, &format!("{title} (yedekten)"), description, &p.new_guid)?
                    .is_some(),
            )
        }
        KIND_SERVICE_START => {
            let p: ServiceStartPayload = parse_payload(payload)?;
            crate::services::services::ensure_editable(&p.service)?;
            let code = parse_start_type_key(&p.new_start_type)?;
            Ok(apply_service_start_type(
                db,
                &format!("{title} (yedekten)"),
                description,
                &p.service,
                code,
            )?
            .is_some())
        }
        other => Err(AppError::InvalidOperation(format!(
            "Bilinmeyen değişiklik türü: {other}"
        ))),
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    const TEST_KEY: &str = r"Software\WinPilot\Test\ChangeEngine";

    #[test]
    fn registry_change_coalesces_and_self_cancels_cleanly() {
        let db = Db::open_in_memory().expect("bellek içi veritabanı");
        registry::delete_value("HKCU", TEST_KEY, "Sample").unwrap();

        // Keyfi bir sistem konumu güvenlik gereği reddedilmeli.
        assert!(matches!(
            apply_registry(
                &db,
                "Yetkisiz",
                "Test",
                "HKLM",
                r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run",
                "Kotu",
                Some(RegData::sz("calc.exe")),
            ),
            Err(AppError::Forbidden(_))
        ));

        // Başlangıç: değer yok -> 1 yazılır -> 1 bekleyen kayıt oluşur.
        let first = apply_registry(
            &db,
            "İlk atama",
            "Test",
            "HKCU",
            TEST_KEY,
            "Sample",
            Some(RegData::dword(1)),
        )
        .unwrap();
        assert!(first.is_some());
        assert_eq!(db.list_changes(true).unwrap().len(), 1);

        // Aynı değere ikinci geçiş: değişiklik yok.
        assert_eq!(
            apply_registry(
                &db,
                "Aynı",
                "Test",
                "HKCU",
                TEST_KEY,
                "Sample",
                Some(RegData::dword(1)),
            )
            .unwrap(),
            None
        );

        // Üçüncü bir değere geçiş (2): tek bekleyen kayıt kalmalı, başlangıç değeri ("Değer yok") korunmalı!
        apply_registry(
            &db,
            "İkinci atama",
            "Test",
            "HKCU",
            TEST_KEY,
            "Sample",
            Some(RegData::dword(2)),
        )
        .unwrap();
        let pending = db.list_changes(true).unwrap();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].title, "İkinci atama");

        // Tek tıkla geri alma doğrudan ilk başlangıç durumuna (değer yok) döndürmeli.
        undo_change(&db, pending[0].id).unwrap();
        assert_eq!(registry::get_raw("HKCU", TEST_KEY, "Sample").unwrap(), None);
        assert!(db.list_changes(true).unwrap().is_empty());

        // Elle başlangıç durumuna döndürme (A -> B -> A) bekleyen kaydı otomatik kapatmalı.
        registry::set_raw("HKCU", TEST_KEY, "Sample", &RegData::dword(10)).unwrap();
        apply_registry(
            &db,
            "Değiştir",
            "Test",
            "HKCU",
            TEST_KEY,
            "Sample",
            Some(RegData::dword(0)),
        )
        .unwrap();
        assert_eq!(db.list_changes(true).unwrap().len(), 1);
        apply_registry(
            &db,
            "Eskiye dön",
            "Test",
            "HKCU",
            TEST_KEY,
            "Sample",
            Some(RegData::dword(10)),
        )
        .unwrap();
        assert!(db.list_changes(true).unwrap().is_empty());

        registry::delete_value("HKCU", TEST_KEY, "Sample").unwrap();
    }
}
