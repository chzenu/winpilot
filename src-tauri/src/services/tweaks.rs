// WinPilot – ince ayarlar, tek tık optimizasyon ve oyun modu iş kuralları.
//
// Her ayar: kullanıcıya açıklama + beklenen fayda + yan etki sunar, gerçek
// sistem durumundan okunur ve uygulandığında geri alınabilir kayıt oluşturur.

use crate::error::AppError;
use crate::models::tweaks::{GamingStatus, TweakInfo};
use crate::platform::registry::RegData;
use crate::platform::{self, power, registry};
use crate::services::changes;
use crate::services::db::Db;

/* ------------------------------------------------------------------ */
/*  Kayıt defteri yolları                                              */
/* ------------------------------------------------------------------ */

const DATA_COLLECTION: &str = r"SOFTWARE\Policies\Microsoft\Windows\DataCollection";
const ADVERTISING_INFO: &str = r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo";
const CONTENT_DELIVERY: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const PRIVACY_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Privacy";
const BG_APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\BackgroundAccessApplications";
const EXPLORER_POLICIES: &str = r"Software\Policies\Microsoft\Windows\Explorer";
const PERSONALIZE: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const EXPLORER_ADVANCED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const DESKTOP: &str = r"Control Panel\Desktop";
const WINDOW_METRICS: &str = r"Control Panel\Desktop\WindowMetrics";
const MOUSE_KEY: &str = r"Control Panel\Mouse";
const GAME_CONFIG: &str = r"System\GameConfigStore";
const GAME_DVR: &str = r"Software\Microsoft\Windows\CurrentVersion\GameDVR";
const PUSH_NOTIFICATIONS: &str = r"Software\Microsoft\Windows\CurrentVersion\PushNotifications";

/* ------------------------------------------------------------------ */
/*  Ayar tanımları                                                     */
/* ------------------------------------------------------------------ */

/// Tweak işlemlerinin desteklediği kayıt defteri değer türleri.
#[derive(Debug, Clone, Copy)]
pub enum RegVal {
    Dword(u32),
    Sz(&'static str),
}

impl RegVal {
    pub fn to_reg_data(self) -> RegData {
        match self {
            RegVal::Dword(value) => RegData::dword(value),
            RegVal::Sz(text) => RegData::sz(text),
        }
    }

    pub fn matches_current(self, hive: &str, path: &str, name: &str) -> bool {
        match self {
            RegVal::Dword(expected) => registry::get_dword(hive, path, name) == Some(expected),
            RegVal::Sz(expected) => registry::get_string(hive, path, name)
                .map(|actual| actual.trim() == expected)
                .unwrap_or(false),
        }
    }
}

/// Bir ayarın tek bir kayıt defteri işlemi.
pub struct RegOp {
    pub hive: &'static str,
    pub path: &'static str,
    pub name: &'static str,
    /// Ayar AÇIKKEN (uygulandığında) yazılacak değer.
    pub on: RegVal,
    /// Ayar KAPALIYKEN (Windows varsayılanı) yazılacak değer.
    /// `None` ise değer silinir (ilke yapılandırılmamış duruma döner).
    pub off: Option<RegVal>,
}

/// Kullanıcıya gösterilen ayar tanımı.
pub struct TweakDef {
    pub id: &'static str,
    pub group: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub benefit: &'static str,
    pub side_effect: &'static str,
    pub requires_admin: bool,
    pub optimize_default: bool,
    pub broadcast_shell: bool,
    pub ops: &'static [RegOp],
}

const DVR_OPS: &[RegOp] = &[
    RegOp {
        hive: "HKCU",
        path: GAME_CONFIG,
        name: "GameDVR_Enabled",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
    RegOp {
        hive: "HKCU",
        path: GAME_DVR,
        name: "AppCaptureEnabled",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
];

const SUGGESTION_OPS: &[RegOp] = &[
    RegOp {
        hive: "HKCU",
        path: CONTENT_DELIVERY,
        name: "SubscribedContent-338388Enabled",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
    RegOp {
        hive: "HKCU",
        path: CONTENT_DELIVERY,
        name: "SubscribedContent-338389Enabled",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
    RegOp {
        hive: "HKCU",
        path: CONTENT_DELIVERY,
        name: "SoftLandingEnabled",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
];

const ANIMATION_OPS: &[RegOp] = &[
    RegOp {
        hive: "HKCU",
        path: WINDOW_METRICS,
        name: "MinAnimate",
        on: RegVal::Sz("0"),
        off: Some(RegVal::Sz("1")),
    },
    RegOp {
        hive: "HKCU",
        path: EXPLORER_ADVANCED,
        name: "TaskbarAnimations",
        on: RegVal::Dword(0),
        off: Some(RegVal::Dword(1)),
    },
];

const MOUSE_RAW_OPS: &[RegOp] = &[
    RegOp {
        hive: "HKCU",
        path: MOUSE_KEY,
        name: "MouseSpeed",
        on: RegVal::Sz("0"),
        off: Some(RegVal::Sz("1")),
    },
    RegOp {
        hive: "HKCU",
        path: MOUSE_KEY,
        name: "MouseThreshold1",
        on: RegVal::Sz("0"),
        off: Some(RegVal::Sz("6")),
    },
    RegOp {
        hive: "HKCU",
        path: MOUSE_KEY,
        name: "MouseThreshold2",
        on: RegVal::Sz("0"),
        off: Some(RegVal::Sz("10")),
    },
];

static TWEAKS: &[TweakDef] = &[
    /* --- Gizlilik --- */
    TweakDef {
        id: "telemetry",
        group: "privacy",
        title: "Telemetri verilerini en aza indir",
        description: "İsteğe bağlı tanılama verilerini kapatır (AllowTelemetry = 0).",
        benefit: "Arka planda daha az tanılama verisi toplanır, hazırlanır ve gönderilir.",
        side_effect: "Windows Insider önizleme programı ve bazı tanılama araçları bu ilkeden etkilenebilir. Yalnızca Pro, Enterprise ve Education sürümlerinde uygulanır.",
        requires_admin: true,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKLM",
            path: DATA_COLLECTION,
            name: "AllowTelemetry",
            on: RegVal::Dword(0),
            off: None,
        }],
    },
    TweakDef {
        id: "ad-id",
        group: "privacy",
        title: "Reklam kimliğini kapat",
        description: "Uygulamaların reklam amaçlı kişiselleştirme kimliğini kullanmasını engeller.",
        benefit: "Uygulamalar arası reklam profillemesi ve izleme azalır.",
        side_effect: "Uygulama içi reklamlar kişiselleştirilmez; daha genel içerikler görünebilir.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: ADVERTISING_INFO,
            name: "Enabled",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    TweakDef {
        id: "tailored-experiences",
        group: "privacy",
        title: "Tanılama verileriyle kişiselleştirilmiş ipuçlarını kapat",
        description: "Microsoft'un tanılama verilerini kullanarak size özel reklam ve ürün önerileri üretmesini kapatır.",
        benefit: "Kullanım alışkanlıklarına dayalı arka plan öneri sorguları durdurulur.",
        side_effect: "Ayarlar ve Başlat menüsündeki kullanım odaklı ipuçları gösterilmez.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: PRIVACY_KEY,
            name: "TailoredExperiencesWithDiagnosticDataEnabled",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    TweakDef {
        id: "suggested-apps",
        group: "privacy",
        title: "Önerilen uygulamaların sessiz kurulumunu kapat",
        description: "Windows'un Başlat menüsüne sponsorlu veya önerilen uygulamaları sessizce indirip kurmasını engeller.",
        benefit: "Beklenmeyen uygulama kurulumları, ağ kullanımı ve disk yazmaları önlenir.",
        side_effect: "Önerilen uygulamalar otomatik gelmez; istediklerinizi Microsoft Store'dan kendiniz kurabilirsiniz.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: CONTENT_DELIVERY,
            name: "SilentInstalledAppsEnabled",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    TweakDef {
        id: "suggestions",
        group: "privacy",
        title: "Başlat menüsü ve bildirim ipucu önerilerini kapat",
        description: "Başlat menüsündeki promosyon içeriklerini ve Windows bildirim ipuçlarını kapatır.",
        benefit: "Daha temiz bir Başlat menüsü ve daha az arka plan içerik isteği sağlar.",
        side_effect: "Yeni özellik ipuçları ve önerilen mağaza içerikleri görünmez.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: SUGGESTION_OPS,
    },
    TweakDef {
        id: "recent-docs",
        group: "privacy",
        title: "Son kullanılan dosya ve klasör geçmişini kapat",
        description: "Dosya Gezgini ve Hızlı Erişim'in son açılan belgeleri izleyip önermesini engeller (Start_TrackDocs = 0).",
        benefit: "Paylaşılan bilgisayarda son çalışılan dosya adları görünmez ve kullanım geçmişi birikmez.",
        side_effect: "Hızlı Erişim'de son kullanılan dosyalar listelenmez; sık kullanılan klasörleri elle sabitleyebilirsiniz.",
        requires_admin: false,
        optimize_default: false,
        broadcast_shell: true,
        ops: &[RegOp {
            hive: "HKCU",
            path: EXPLORER_ADVANCED,
            name: "Start_TrackDocs",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    /* --- Performans --- */
    TweakDef {
        id: "background-apps",
        group: "performance",
        title: "Mağaza (UWP) uygulamalarının arka plan çalışmasını sınırla",
        description: "Kullanmadığınız Microsoft Store uygulamalarının arka planda sürekli uyanık kalmasını devre dışı bırakır.",
        benefit: "Boştaki bellek tüketimi, arka plan ağ etkinliği ve dizüstü pil harcaması düşer.",
        side_effect: "Posta, Takvim veya Hava Durumu gibi mağaza uygulamaları yalnızca açıldıklarında eşitlenir.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: BG_APPS,
            name: "GlobalUserDisabled",
            on: RegVal::Dword(1),
            off: Some(RegVal::Dword(0)),
        }],
    },
    TweakDef {
        id: "bing-search",
        group: "performance",
        title: "Başlat menüsü aramasında Bing web sonuçlarını kapat",
        description: "Windows arama kutusunda her tuş vuruşunda Bing web sorgusu yapılmasını kapatır; yalnızca yerel dosya ve uygulamalar aranır.",
        benefit: "Başlat menüsü araması çok daha hızlı yanıt verir ve dış ağ trafiği azalır.",
        side_effect: "Görev çubuğu arama kutusundan doğrudan web araması yapılmaz (tarayıcı kullanmanız gerekir).",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: EXPLORER_POLICIES,
            name: "DisableSearchBoxSuggestions",
            on: RegVal::Dword(1),
            off: None,
        }],
    },
    TweakDef {
        id: "menu-show-delay",
        group: "performance",
        title: "Menü açılış gecikmesini hızlandır",
        description: "Windows bağlam ve alt menülerinin varsayılan 400 ms bekleme süresini 20 ms'ye düşürür.",
        benefit: "Sağ tık ve alt menü geçişleri belirgin biçimde daha tepkisel hissedilir.",
        side_effect: "Fareyi alt menüler üzerinde gezdirirken menüler neredeyse anında açılır (oturum yenilendiğinde tam etkili olur).",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: true,
        ops: &[RegOp {
            hive: "HKCU",
            path: DESKTOP,
            name: "MenuShowDelay",
            on: RegVal::Sz("20"),
            off: Some(RegVal::Sz("400")),
        }],
    },
    /* --- Görünüm ve Masaüstü --- */
    TweakDef {
        id: "transparency",
        group: "appearance",
        title: "Şeffaflık (Acrylic / Mica) efektlerini kapat",
        description: "Başlat menüsü, görev çubuğu ve pencerelerdeki bulanık/şeffaf yüzey efektlerini kapatır.",
        benefit: "Özellikle tümleşik veya eski ekran kartlarında DWM grafik yükünü ve gecikmeyi azaltır.",
        side_effect: "Arayüz şeffaflığı kalkar; Windows panelleri düz koyu/açık yüzeyle görünür.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: true,
        ops: &[RegOp {
            hive: "HKCU",
            path: PERSONALIZE,
            name: "EnableTransparency",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    TweakDef {
        id: "animations",
        group: "appearance",
        title: "Pencere ve görev çubuğu animasyonlarını kapat",
        description: "Pencere küçültme/büyütme (WindowMetrics\\MinAnimate) ve görev çubuğu animasyonlarını devre dışı bırakır.",
        benefit: "Pencere geçişleri anında gerçekleşir; düşük donanımda masaüstü daha çevik çalışır.",
        side_effect: "Pencere küçültme ve görev çubuğu geçiş animasyonları kaldırılır.",
        requires_admin: false,
        optimize_default: false,
        broadcast_shell: true,
        ops: ANIMATION_OPS,
    },
    TweakDef {
        id: "show-file-extensions",
        group: "appearance",
        title: "Bilinen dosya türlerinin uzantılarını göster",
        description: "Dosya Gezgini'nde .exe, .pdf, .zip gibi dosya uzantılarının gizlenmesini kapatır (HideFileExt = 0).",
        benefit: "Sahte uzantılı zararlı dosyaları (örn. belge.pdf.exe) ayırt etmeyi kolaylaştırır ve dosya yönetimini netleştirir.",
        side_effect: "Dosya adlarının sonunda uzantıları her zaman görünür; yeniden adlandırırken uzantıyı korumanız gerekir.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: true,
        ops: &[RegOp {
            hive: "HKCU",
            path: EXPLORER_ADVANCED,
            name: "HideFileExt",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    /* --- Oyun ve Odak --- */
    TweakDef {
        id: "game-dvr",
        group: "gaming",
        title: "Oyun kaydı (Game DVR) arka plan yakalamayı kapat",
        description: "Oyun içi arka plan video yakalamayı (Game DVR) ve Xbox Game Bar kayıt tamponunu kapatır.",
        benefit: "Oyunlarda arka plan GPU kodlama yükü kalkar; FPS dalgalanmaları (%1 low) ve VRAM kullanımı iyileşir.",
        side_effect: "Win+Alt+R ile oyun klibi kaydı çalışmaz; ekran görüntüsü ve harici kayıt araçları etkilenmez.",
        requires_admin: false,
        optimize_default: true,
        broadcast_shell: false,
        ops: DVR_OPS,
    },
    TweakDef {
        id: "notifications",
        group: "gaming",
        title: "Bildirim balonlarını (Toast) sustur",
        description: "Uygulama açılır bildirim balonlarını kapatır.",
        benefit: "Tam ekran oyun ve odaklanma sırasında bildirim kesintileri ve arka plan uyanmaları azalır.",
        side_effect: "Windows bildirim balonları sessiz kalır (Tek Tık Optimizasyon'da varsayılan seçili değildir).",
        requires_admin: false,
        optimize_default: false,
        broadcast_shell: false,
        ops: &[RegOp {
            hive: "HKCU",
            path: PUSH_NOTIFICATIONS,
            name: "ToastEnabled",
            on: RegVal::Dword(0),
            off: Some(RegVal::Dword(1)),
        }],
    },
    TweakDef {
        id: "mouse-acceleration",
        group: "gaming",
        title: "Fare ivmesini kapat (1:1 ham işaretçi hassasiyeti)",
        description: "Windows 'İşaretçi hassasiyetini artır' eğrisini kapatarak fiziksel fare hareketiyle imleç mesafesini birebir eşler.",
        benefit: "FPS ve rekabetçi oyunlarda tutarlı kas hafızası ve doğrusal nişan hassasiyeti sağlar.",
        side_effect: "Masaüstünde fare ivmesine alışkın kullanıcılar imleç hızını farklı hissedebilir (oturum yenilendiğinde tam etkili olur).",
        requires_admin: false,
        optimize_default: false,
        broadcast_shell: true,
        ops: MOUSE_RAW_OPS,
    },
];

/// Oyun modunun yönettiği ayarlar.
const GAMING_TWEAK_IDS: &[&str] = &["game-dvr", "notifications"];

/* ------------------------------------------------------------------ */
/*  Okuma ve model dönüşümü                                            */
/* ------------------------------------------------------------------ */

pub fn group_label(group: &str) -> &'static str {
    match group {
        "privacy" => "Gizlilik ve Telemetri",
        "performance" => "Performans ve Arka Plan",
        "appearance" => "Görünüm ve Masaüstü",
        "gaming" => "Oyun ve Odak",
        _ => "Diğer",
    }
}

pub fn find(id: &str) -> Option<&'static TweakDef> {
    TWEAKS.iter().find(|def| def.id == id)
}

/// Windows Home (Core) sürümü mü? Telemetri ilkesi Home'da yok sayılır.
fn is_home_edition() -> bool {
    match registry::get_string(
        "HKLM",
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "EditionID",
    ) {
        Some(edition) => edition.starts_with("Core") || edition == "Starter",
        None => false,
    }
}

/// Ayarın bu sistemde uygulanabilir olup olmadığını döndürür.
fn availability(def: &TweakDef) -> (bool, Option<String>) {
    if def.id == "telemetry" && is_home_edition() {
        (
            false,
            Some(
                "Windows Home sürümü telemetri ilkesini yok sayar; bu ayar yalnızca Pro, Enterprise ve Education sürümlerinde etkilidir."
                    .to_string(),
            ),
        )
    } else {
        (true, None)
    }
}

/// Ayarın gerçek sistem durumunu okur: tüm işlemler beklenen `on` değerinde mi?
fn read_applied(def: &TweakDef) -> bool {
    def.ops
        .iter()
        .all(|op| op.on.matches_current(op.hive, op.path, op.name))
}

fn to_info(def: &TweakDef) -> TweakInfo {
    let (available, unavailable_reason) = availability(def);
    TweakInfo {
        id: def.id.to_string(),
        group: def.group.to_string(),
        group_label: group_label(def.group).to_string(),
        title: def.title.to_string(),
        description: def.description.to_string(),
        benefit: def.benefit.to_string(),
        side_effect: def.side_effect.to_string(),
        requires_admin: def.requires_admin,
        available,
        unavailable_reason,
        optimize_default: def.optimize_default,
        applied: available && read_applied(def),
    }
}

/// Kayıt defteri hedefinin WinPilot'un tanımlı ayarlarından biri olup olmadığını doğrular.
///
/// Yedek dosyaları ve yerel veritabanı kullanıcı tarafından değiştirilebildiği için
/// geri yükleme/geri alma sırasında keyfi kayıt defteri yollarına yazılması engellenir.
pub fn allows_registry_target(hive: &str, path: &str, name: &str) -> bool {
    TWEAKS.iter().any(|def| {
        def.ops.iter().any(|op| {
            op.hive.eq_ignore_ascii_case(hive)
                && op.path.eq_ignore_ascii_case(path)
                && op.name.eq_ignore_ascii_case(name)
        })
    })
}

/// Tüm ayarları gerçek sistem durumlarıyla listeler.
pub fn list_tweaks() -> Vec<TweakInfo> {
    TWEAKS.iter().map(to_info).collect()
}

/* ------------------------------------------------------------------ */
/*  Uygulama                                                           */
/* ------------------------------------------------------------------ */

fn require_admin(def: &TweakDef) -> Result<(), AppError> {
    if def.requires_admin && !platform::is_process_elevated() {
        Err(AppError::PermissionDenied)
    } else {
        Ok(())
    }
}

/// Tek bir ayarı uygular veya Windows varsayılanına döndürür.
///
/// Değişen her kayıt defteri değeri için geri alınabilir kayıt oluşturulur;
/// en az bir değişiklik olduysa geçmişe bir kayıt eklenir.
/// Dönen değer: sistemde gerçekten bir değişiklik yapıldı mı?
pub fn set_tweak(
    db: &Db,
    id: &str,
    enable: bool,
    category: &str,
    history_title: Option<&str>,
) -> Result<bool, AppError> {
    let def = find(id).ok_or_else(|| AppError::NotFound(format!("Ayar bulunamadı: {id}")))?;
    let (available, reason) = availability(def);
    if !available {
        return Err(AppError::InvalidOperation(reason.unwrap_or_else(|| {
            "Bu ayar bu Windows sürümünde kullanılamıyor.".to_string()
        })));
    }
    require_admin(def)?;

    let mut changed = false;
    for op in def.ops {
        let new_value = if enable {
            Some(op.on.to_reg_data())
        } else {
            op.off.map(RegVal::to_reg_data)
        };
        let change_title = if enable {
            format!("Ayar uygulandı: {}", def.title)
        } else {
            format!("Ayar geri alındı: {}", def.title)
        };
        let description = format!("{} Faydası: {}", def.description, def.benefit);
        if changes::apply_registry(
            db,
            &change_title,
            &description,
            op.hive,
            op.path,
            op.name,
            new_value,
        )?
        .is_some()
        {
            changed = true;
        }
    }

    if changed {
        if def.broadcast_shell {
            platform::broadcast_setting_change();
        }
        let title = history_title.map(str::to_string).unwrap_or_else(|| {
            if enable {
                format!("Ayar uygulandı: {}", def.title)
            } else {
                format!("Ayar geri alındı: {}", def.title)
            }
        });
        db.add_history(category, &title, def.description, true, true, Some(def.id))?;
    }
    Ok(changed)
}

/// Tek tık optimizasyon: verilen ayarların tümünü uygular, kısmi hataları raporlar.
pub fn apply_optimization(
    db: &Db,
    ids: &[String],
) -> Result<crate::models::services::OptimizeSummary, AppError> {
    if ids.is_empty() {
        return Err(AppError::InvalidOperation(
            "Uygulanacak en az bir ayar seçmelisiniz.".into(),
        ));
    }

    for id in ids {
        if find(id).is_none() {
            return Err(AppError::NotFound(format!("Ayar bulunamadı: {id}")));
        }
    }

    let mut applied_titles = Vec::new();
    let mut failures = Vec::new();
    for id in ids {
        let def = find(id).expect("yukarıda doğrulandı");
        match set_tweak(db, id, true, "optimize", None) {
            Ok(true) => applied_titles.push(def.title.to_string()),
            Ok(false) => { /* zaten uygulanmış; hata değil */ }
            Err(error) => failures.push(format!("{}: {error}", def.title)),
        }
    }

    let applied_count = applied_titles.len();
    if applied_count > 0 {
        let detail = format!(
            "{} ayar uygulandı{}.",
            applied_count,
            if failures.is_empty() {
                String::new()
            } else {
                format!(", {} ayar uygulanamadı", failures.len())
            }
        );
        db.add_history(
            "optimize",
            "Tek tık optimizasyon",
            &detail,
            failures.is_empty(),
            true,
            Some("optimize"),
        )?;
    }

    if applied_count == 0 && !failures.is_empty() {
        return Err(AppError::InvalidOperation(format!(
            "Hiçbir ayar uygulanamadı: {}",
            failures.join(" | ")
        )));
    }

    Ok(crate::models::services::OptimizeSummary {
        applied_count,
        applied_titles,
        failures,
    })
}

/* ------------------------------------------------------------------ */
/*  Oyun modu                                                          */
/* ------------------------------------------------------------------ */

fn gaming_tweak_applied(id: &str) -> bool {
    find(id).map(read_applied).unwrap_or(false)
}

/// Sistemde tanımlı en yüksek performanslı güç planı GUID'ini bulur (Nihai Performans veya Yüksek Performans).
fn best_performance_plan_guid() -> Option<&'static str> {
    if power::plan_name(power::ULTIMATE_PERFORMANCE_GUID).is_some() {
        Some(power::ULTIMATE_PERFORMANCE_GUID)
    } else if power::plan_name(power::HIGH_PERFORMANCE_GUID).is_some() {
        Some(power::HIGH_PERFORMANCE_GUID)
    } else {
        None
    }
}

fn is_performance_plan_guid(guid: &str) -> bool {
    guid.eq_ignore_ascii_case(power::HIGH_PERFORMANCE_GUID)
        || guid.eq_ignore_ascii_case(power::ULTIMATE_PERFORMANCE_GUID)
}

/// Oyun modunun gerçek sistem durumunu okur.
///
/// Modern Standby (S0) dizüstü bilgisayarlarda Yüksek Performans güç planı Windows tarafından
/// gizlenmiş olabilir; bu durumda diğer tüm bileşenler etkinse Oyun Modu etkin kabul edilir.
pub fn gaming_status() -> Result<GamingStatus, AppError> {
    let game_dvr_off = gaming_tweak_applied("game-dvr");
    let notifications_off = gaming_tweak_applied("notifications");
    let (guid, name) = power::active_plan_name()?;
    let high_performance_available = best_performance_plan_guid().is_some();
    let high_performance_active = is_performance_plan_guid(&guid);
    let active = game_dvr_off
        && notifications_off
        && (!high_performance_available || high_performance_active);
    Ok(GamingStatus {
        active,
        game_dvr_off,
        notifications_off,
        high_performance_active,
        high_performance_available,
        power_plan_guid: guid,
        power_plan_name: name,
    })
}

/// Oyun modunu açar veya kapatır.
///
/// açar: Game DVR kapatılır, bildirimler susturulur, güç planı varsa "Yüksek/Nihai performans" yapılır.
/// kapatır: ayarlar Windows varsayılanına döner, güç planı kullanıcının önceki planına (veya Dengeli'ye) döndürülür.
/// Her adım geri alınabilir kayıt olarak saklanır.
pub fn set_gaming_mode(db: &Db, enable: bool) -> Result<GamingStatus, AppError> {
    let mut changed_any = false;

    for id in GAMING_TWEAK_IDS {
        let title = if enable {
            String::from("Oyun Modu: ayar uygulandı")
        } else {
            String::from("Oyun Modu: ayar geri alındı")
        };
        let def = find(id).expect("oyun modu ayarı tanımlı");
        let history = format!("{title}: {}", def.title);
        if set_tweak(db, id, enable, "gaming", Some(&history))? {
            changed_any = true;
        }
    }

    if enable {
        let (active_guid, _) = power::active_plan_name()?;
        if !is_performance_plan_guid(&active_guid) {
            if let Some(target_guid) = best_performance_plan_guid() {
                let plan_label =
                    power::plan_name(target_guid).unwrap_or_else(|| "Yüksek performans".into());
                if changes::apply_power_plan(
                    db,
                    &format!("Oyun Modu: {plan_label} güç planı"),
                    "Oyun sırasında gecikmeyi azaltmak için yüksek performanslı güç planı seçildi.",
                    target_guid,
                )?
                .is_some()
                {
                    db.add_history(
                        "gaming",
                        &format!("Güç planı: {plan_label}"),
                        "Oyun Modu etkinleştirildi.",
                        true,
                        true,
                        Some("gaming"),
                    )?;
                    changed_any = true;
                }
            }
        }
    } else {
        let (active_guid, _) = power::active_plan_name()?;
        if is_performance_plan_guid(&active_guid) {
            let restore_guid = changes::pending_power_plan_baseline(db)
                .filter(|guid| !is_performance_plan_guid(guid) && power::plan_name(guid).is_some())
                .or_else(|| {
                    power::plan_name(power::BALANCED_GUID).map(|_| power::BALANCED_GUID.to_string())
                });
            if let Some(target_guid) = restore_guid {
                let plan_label = power::plan_name(&target_guid).unwrap_or_else(|| "Dengeli".into());
                if changes::apply_power_plan(
                    db,
                    &format!("Oyun Modu kapatıldı: {plan_label} güç planı"),
                    "Güç planı Oyun Modu öncesi duruma döndürüldü.",
                    &target_guid,
                )?
                .is_some()
                {
                    db.add_history(
                        "gaming",
                        &format!("Güç planı: {plan_label}"),
                        "Oyun Modu kapatıldı.",
                        true,
                        true,
                        Some("gaming"),
                    )?;
                    changed_any = true;
                }
            }
        }
    }

    if changed_any {
        db.add_history(
            "gaming",
            if enable {
                "Oyun Modu etkinleştirildi"
            } else {
                "Oyun Modu kapatıldı"
            },
            "Oyun kaydı, bildirimler ve güç planı ayarları güncellendi.",
            true,
            true,
            Some("gaming"),
        )?;
    }

    gaming_status()
}

/* ------------------------------------------------------------------ */
/*  Güç planları                                                       */
/* ------------------------------------------------------------------ */

/// Etkin güç planını değiştirir (geri alınabilir kayıtla) ve güncel listeyi döndürür.
pub fn set_power_plan(db: &Db, guid: &str) -> Result<Vec<power::PowerPlan>, AppError> {
    let new_name =
        power::plan_name(guid).ok_or_else(|| AppError::NotFound("Güç planı bulunamadı.".into()))?;
    let title = format!("Güç planı: {new_name}");
    let description = format!("Etkin güç planı '{new_name}' olarak değiştirildi.");
    if changes::apply_power_plan(db, &title, &description, guid)?.is_some() {
        db.add_history(
            "tweak",
            &title,
            &description,
            true,
            true,
            Some("power_plan"),
        )?;
    }
    power::list_power_plans()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_are_unique_and_complete() {
        let mut ids: Vec<&str> = TWEAKS.iter().map(|def| def.id).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total, "ayar kimlikleri benzersiz olmalı");
        assert!(total >= 15);
        for def in TWEAKS {
            assert!(!def.title.trim().is_empty());
            assert!(!def.ops.is_empty(), "{} en az bir işlem içermeli", def.id);
            assert_ne!(group_label(def.group), "Diğer");
        }
        for id in GAMING_TWEAK_IDS {
            assert!(find(id).is_some(), "oyun modu ayarı tanımlı olmalı: {id}");
        }
    }

    #[test]
    fn real_system_tweak_states_are_readable() {
        let tweaks = list_tweaks();
        assert!(!tweaks.is_empty());
        for tweak in &tweaks {
            assert!(!tweak.group_label.is_empty());
            if !tweak.available {
                assert!(tweak.unavailable_reason.is_some());
            }
        }
    }
}
