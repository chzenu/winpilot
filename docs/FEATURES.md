# Özellik Açıklamaları

Bu belge WinPilot'un modüllerini, gerçek veri kaynaklarını, geri alma davranışını ve güvenlik sınırlarını açıklar.

> **Sürüm durumu:** v0.2.0 — tüm modüller etkindir. Hiçbir ekranda sahte veri, rastgele değer veya çalışmayan buton bulunmaz.

---

## Genel Bakış

### Kontrol merkezi (hero)

- Sistemin anlık yetki durumu, değişiklik motorunun geri alınabilirlik durumu, güvenlik kalkanı ve yerel veri saklama özeti.
- Hızlı eylemler: **Tek Tık Optimizasyon**, **İnce Ayarlar**, **Geri Yükleme**.
- Bilgisayar adı, işletim sistemi ve oturum kullanıcısı gerçek değerlerle gösterilir.

### Canlı izleme

| Ölçüm | Kaynak | Not |
| --- | --- | --- |
| CPU kullanımı (toplam + mantıksal çekirdek başına) | `sysinfo` | 1,5 saniyede bir örneklenir; geçmiş son 60 nokta tutulur |
| Bellek | `sysinfo` | Kullanılan / toplam bayt ve yüzde |
| GPU | DXGI adaptörleri + PDH sayaçları (`sysinfo`) | Kullanım veya bellek sayaçları okunamazsa açıkça "—" gösterilir |
| Disk | `sysinfo::Disks` | Bölüm doluluğu, okuma/yazma hızı; toplamı sıfır olan bölümler atlanır |
| Süreçler | `sysinfo::System` | En çok bellek kullanan 5 süreç; CPU yüzdeleri mantıksal işlemci sayısına göre ölçeklenir |
| Çalışma süresi | `sysinfo::System::uptime` | KPI şeridinde gösterilir |

Pencere kapatıldığında veya sayfadan ayrıldığında örnekleme durur.

### Sistem bilgileri

Windows'tan doğrudan okunan gerçek, anlık değerler:

| Bilgi | Kaynak | Not |
| --- | --- | --- |
| İşlemci modeli | `sysinfo` (CPU markası) | Örn. "AMD Ryzen 7 5800X 8-Core Processor" |
| Fiziksel / mantıksal çekirdek | `sysinfo` | Fiziksel çekirdek raporlanamazsa mantıksal sayıya düşülür |
| Toplam bellek | `sysinfo` | Bayt cinsinden okunur, GB olarak gösterilir |
| İşletim sistemi adı, sürüm adı, derleme | `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion`, yedek `sysinfo` | Derleme 22000+ ise ürün adı "Windows 11" olarak düzeltilir |
| Mimari | `sysinfo` | |
| Bilgisayar adı, kullanıcı | `sysinfo` / oturum ortamı | |
| Anlık süreç sayısı | `sysinfo` süreç taraması | Komut çalıştığı andaki sayı |
| Yönetici yetkisi | Win32 `OpenProcessToken` + `TokenElevation` | Sürecin yükseltilmiş olması ölçüt alınır |

- Değerler `get_system_info` Tauri komutuyla alınır; bloklayıcı tarama `spawn_blocking` içinde çalışır.
- Herhangi bir zorunlu değer okunamazsa komut açık bir hata döndürür; arayüz "Tekrar dene" seçeneği sunar.

---

## Tek Tık Optimizasyon

1. Kullanılabilir, henüz uygulanmamış ve varsayılan olarak güvenli öneriler seçili gelir.
2. Her kartta kategori, açıklama, beklenen fayda, olası yan etki ve gerekiyorsa yönetici izni etiketi bulunur.
3. Kullanıcı seçimi değiştirebilir; "Tümünü seç" / "Seçimi temizle" kullanabilir.
4. Onay penceresi uygulanacak ayarları listeler; onay olmadan hiçbir yazma yapılmaz.
5. Sonuç raporu uygulananları ve varsa başarısız olanları ayrı ayrı gösterir. Her uygulama geri alınabilir kayıt oluşturur.

## Arka Plan Yöneticisi

- Süreçler gerçek CPU, bellek, PID, ebeveyn PID, kullanıcı, dosya yolu, başlangıç zamanı ve durum bilgisiyle listelenir.
- Arama (ad, PID, kullanıcı, yol), filtre (Tümü / Sonlandırılabilir / Korumalı), sıralama (bellek / CPU / ad) ve 4 saniyelik canlı yenileme.
- Sonlandırma öncesi onay ile veri kaybı ve geri alınamazlık açıkça belirtilir; işlem geçmişe kaydedilir.
- **Korunan süreçler:** PID 0/4, WinPilot ve üst süreci, `System`, `Registry`, `Memory Compression`, `Secure System`, `smss`, `csrss`, `wininit`, `winlogon`, `services`, `lsass`, `lsaiso`, `fontdrvhost`, `dwm`, `svchost`, Defender/güvenlik bileşenleri.

## Başlangıç Yöneticisi

- Kaynaklar: `HKCU`/`HKLM` Run, 32-bit HKLM Run, kullanıcı ve tüm kullanıcılar Başlangıç klasörü.
- Öğe adı, komut/yol, konum, kaynak türü, yönetici gereksinimi ve koruma durumu gösterilir.
- Açma/kapatma, dosya veya girdiyi silmeden Windows'un kullandığı `StartupApproved` ikili değerini yazar; işlem geri alınabilir.
- Değer adında `:` bulunsa bile kimlik ayrıştırma güvenlidir. Öğe gerçek kaynakta yoksa işlem reddedilir.
- Zaten istenen durumdaki öğe için yeni kayıt/zaman damgası üretilmez.
- **Korunan öğeler:** Windows Güvenlik / Defender sistem tepsisi bileşenleri devre dışı bırakılamaz.

## Windows Servis Yöneticisi

- `EnumServicesStatusExW` ve yapılandırma sorgularıyla tüm Win32 servisleri okunur.
- Her servis için görünen ad, ad, açıklama, durum, PID, başlangıç türü, hesap ve ikili yol alınır.
- Başlangıç türü değişikliği (`Otomatik` / `Elle` / `Devre dışı`) geri alınabilir; başlatma/durdurma geri alınamaz olarak açıkça belirtilir ve geçmişe yazılır.
- Servis başlatma/durdurma isteğinden sonra kısa süre hedef durum beklenir.
- **Korunan servisler:**
  - Çekirdek: `DcomLaunch`, `RpcSs`, `RpcEptMapper`, `Power`, `PlugPlay`, `BrokerInfrastructure`, `SystemEventsBroker`, `EventLog`, `Schedule`, `ProfSvc`, `UserManager`, `SamSs`, `LSM`, `gpsvc`, `CryptSvc`, `StateRepository`, `nsi`, `Winmgmt`, `KeyIso`, `AppInfo`
  - Güvenlik: `WinDefend`, `WdNisSvc`, `WdBoot`, `WdFilter`, `MdBoot`/`MdCore`, `Sense`, `SecurityHealthService`, `wscsvc`, `mpssvc`, `mpsdrv`, `bfe`, `WebThreatDefSvc`, `WebThreatDefUserSvc`
  - Güncelleme: `wuauserv`, `bits`, `UsoSvc`, `WAASMedicSvc`, `TrustedInstaller`, `DoSvc`
  - Kullanıcı oturumu örnekleri (`ad_17a4e3` gibi `_<hex>` ekli adlar) taban adına göre korunur.
- Değişiklikler yönetici izni gerektirir; izin yoksa kullanıcıya açık mesaj verilir.

## Oyun Modu

Tek anahtarla yönetilen bileşenler:

1. **Game DVR arka plan yakalama:** `GameDVR_Enabled = 0`, `AppCaptureEnabled = 0`.
2. **Bildirim balonları:** `ToastEnabled = 0`.
3. **Güç planı:** Sistemde varsa Nihai Performans, yoksa Yüksek Performans planına geçilir.

- Durum doğrudan kayıt defteri ve etkin güç planından okunur.
- Modern Standby (S0) dizüstü bilgisayarlarda yüksek performans planı Windows tarafından gizlenmiş olabilir; bu durumda diğer iki bileşen etkinse Oyun Modu etkin kabul edilir ve arayüz bunu açıkça belirtir.
- Kapatıldığında kayıt defteri ayarları Windows varsayılanına, güç planı ise kullanıcının Oyun Modu öncesi planına (yoksa Dengeli'ye) döner.
- Tüm değişiklikler geri alma kaydı oluşturur.

## İnce Ayarlar

Her ayar; açıklama, beklenen fayda, olası yan etki, yönetici gereksinimi ve gerçek sistem durumuyla listelenir. Kayıt defteri değişiklikleri geri alınabilir; uygun olanlarda kabuk `WM_SETTINGCHANGE` ile bilgilendirilir.

| Grup | Ayar | Hedef |
| --- | --- | --- |
| Gizlilik ve Telemetri | Telemetriyi en aza indir (Pro/Enterprise/Education) | `HKLM\...\DataCollection\AllowTelemetry = 0` |
| Gizlilik | Reklam kimliğini kapat | `HKCU\...\AdvertisingInfo\Enabled = 0` |
| Gizlilik | Tanılama tabanlı kişiselleştirilmiş ipuçlarını kapat | `HKCU\...\Privacy\TailoredExperiencesWithDiagnosticDataEnabled = 0` |
| Gizlilik | Önerilen uygulamaların sessiz kurulumunu kapat | `...\ContentDeliveryManager\SilentInstalledAppsEnabled = 0` |
| Gizlilik | Başlat menüsü ve ipucu önerilerini kapat | `SubscribedContent-338388Enabled`, `-338389Enabled`, `SoftLandingEnabled = 0` |
| Gizlilik | Son kullanılan dosya ve klasör geçmişini kapat | `...\Explorer\Advanced\Start_TrackDocs = 0` |
| Performans | Mağaza uygulamalarının arka plan çalışmasını sınırla | `...\BackgroundAccessApplications\GlobalUserDisabled = 1` |
| Performans | Başlat menüsü aramasında Bing web sonuçlarını kapat | `HKCU\Software\Policies\Microsoft\Windows\Explorer\DisableSearchBoxSuggestions = 1` |
| Performans | Menü açılış gecikmesini hızlandır | `Control Panel\Desktop\MenuShowDelay = "20"` |
| Görünüm | Şeffaflık efektlerini kapat | `...\Themes\Personalize\EnableTransparency = 0` |
| Görünüm | Pencere ve görev çubuğu animasyonlarını kapat | `WindowMetrics\MinAnimate = "0"`, `TaskbarAnimations = 0` |
| Görünüm | Bilinen dosya uzantılarını göster | `...\Explorer\Advanced\HideFileExt = 0` |
| Oyun ve Odak | Game DVR arka plan yakalamayı kapat | `GameDVR_Enabled = 0`, `AppCaptureEnabled = 0` |
| Oyun ve Odak | Bildirim balonlarını sustur | `...\PushNotifications\ToastEnabled = 0` |
| Oyun ve Odak | Fare ivmesini kapat | `Control Panel\Mouse\MouseSpeed = "0"`, `MouseThreshold1/2 = "0"` |

> Not: Tabloda 15 ayar kimliği (`id`) bulunur; bazı ayarlar birden fazla kayıt defteri değeri yönetir.

### Güç Planı

Sistemde tanımlı güç planları listelenir; etkin plan değişikliği geri alınabilir kayıt oluşturur.

## Geri Yükleme ve Yedekleme

### Bekleyen değişiklikler

- Kayıt defteri değeri, güç planı ve servis başlangıç türü değişiklikleri `%APPDATA%\WinPilot\winpilot.db` SQLite veritabanında saklanır.
- Aynı hedefe yapılan yeni değişiklikler tek kayıtta birleştirilir; ilk başlangıç değeri korunur. Kullanıcı ayarı elle ilk duruma döndürürse bekleyen kayıt otomatik kapanır.
- Tek tek veya en yeniden eskiye toplu geri alma; kısmi hatalar raporlanır.

### Yedekler

- Yedekler `%APPDATA%\WinPilot\backups` klasöründe `winpilot-yedek-<zaman>.json` biçiminde tutulur.
- Yedek oluşturma atomiktir; boyut (5 MB) ve değişiklik sayısı (2.000) sınırları vardır.
- Geri yükleme, yedekteki değişiklikleri güncel sistem durumuna göre yeniden uygular ve her biri için taze geri alma kaydı oluşturur.
- Dosya adı doğrulaması yol geçişini engeller; geri yüklemede yalnızca allowlist'teki hedeflere yazılabilir.

### Geçmiş

Uygulanan ayarlar, başlangıç/servis işlemleri, süreç sonlandırmaları, geri almalar, yedek işlemleri ve hatalar zaman sırasıyla SQLite `history` tablosunda tutulur.

---

## Güvenlik ilkeleri

WinPilot aşağıdaki özellikleri **hiçbir sürümde** geliştirmez:

- Windows Defender'ı kapatma
- Güvenlik duvarını devre dışı bırakma
- Windows Update'i devre dışı bırakma
- Kritik Windows servislerini veya süreçlerini kapatma
- Sistem dosyalarını silme
- Kullanıcı dosyalarını otomatik silme
- Güvenlik önlemlerini aşma
- Gizli veya izinsiz sistem değişiklikleri

Ek ilkeler:

- Tauri izinleri en az yetkiyle sınırlıdır (`core:default`); yeni izinler gerekçesiyle eklenir.
- CSP yalnızca yerel kaynaklara ve Tauri IPC'ye izin verir.
- Yönetici izni gereken işlemlerden önce kullanıcı bilgilendirilir; uygulama kendini gizlice yükseltmez.
- Ağ üzerinden veri gönderilmez; uygulama çevrimdışı çalışır.
- Yedek/DB kaynaklı kayıt defteri yazmaları hedef, tür ve boyut doğrulamasından geçer.
