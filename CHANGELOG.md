# Değişiklik Günlüğü

Bu proje [Semantic Versioning](https://semver.org/lang/tr/) sürümlemeyi izler.

## [0.2.0] – Tam sürüm, güvenlik sertleştirmesi ve yeni arayüz – 2026-12-30

### Eklendi

- **Yeni tasarım sistemi:** Obsidyen–aurora arka plan, cam paneller, yeniden tasarlanan kenar çubuğu/üst çubuk, canlı KPI şeridi, gelişmiş tipografi ve odak halkaları.
- **Genel Bakış:** Hızlı eylem kartları (Tek Tık Optimizasyon, İnce Ayarlar, Geri Yükleme), sistem özeti paneli ve CPU/bellek/disk/süreç KPI kutuları.
- **İnce Ayarlar kataloğu 15 ayara genişletildi:** performans/arka plan kategorisi (UWP arka plan uygulamaları, Bing arama önerileri, menü gecikmesi), dosya uzantıları, fare ivmesi ve kişiselleştirilmiş ipuçları eklendi.
- **Yedekleme:** Atomik dosya yazımı (geçici dosya + yeniden adlandırma), boyut ve değişiklik sayısı sınırları.
- **Oyun Modu:** Nihai performans güç planı desteği, Modern Standby dizüstülerde güç planı tanımlı değilse diğer bileşenlerle çalışma ve kapatınca kullanıcının önceki güç planına dönme.
- **GitHub altyapısı:** CI (typecheck, build, fmt, clippy, test), etiketle tetiklenen Windows sürüm iş akışı, issue/PR şablonları, Dependabot, `SECURITY.md`, `.editorconfig`.
- **Testler:** Kayıt defteri değişiklik birleştirme/iptal, allowlist reddi, korumalı servisler ve başlangıç öğeleri için yeni birim testleri (18 test).
- **Arayüz:** Sayfaların tembel yüklenmesi (kod bölme), onay penceresinde odak tuzağı ve `aria-labelledby`, iyileştirilmiş hata kurtarma ekranı.

### Düzeltildi

- Aynı ayarın ileri–geri değiştirilmesi artık çakışan geri alma kayıtları bırakmıyor; ilk başlangıç değeri korunuyor.
- Servis başlatma/durdurma işlemleri hedef duruma kısa süre bekleyerek daha güvenilir durum raporluyor.
- Süreç CPU yüzdeleri mantıksal işlemci sayısına göre ölçekleniyor (Windows Görev Yöneticisi ile uyumlu).
- Başlangıç öğeleri kimlikleri değer adında `:` bulunduğunda doğru ayrıştırılıyor; zaten istenen durumdaysa gereksiz kayıt oluşturulmuyor.
- Başlangıç klasörü dışına yol geçişi denemeleri ve bulunmayan öğeler reddediliyor.
- Başlangıçta boş olan disk bölümleri atlanıyor; kritik süreç/servis koruma listeleri genişletildi (per-user servis örnekleri dahil).
- Konsolsuz derlemede başlangıç hataları sessiz kapanmak yerine yerel hata penceresi gösteriyor.
- Tasarımda sayfa başlıklarının üst çubukta tekrar etmesi giderildi.

### Güvenlik

- Kayıt defteri geri alma/yeniden uygulama işlemleri yalnızca WinPilot allowlist'indeki hedeflere yazabiliyor; keyfi HKLM/HKCU yolları reddediliyor.
- Kayıt defteri değer türü ve boyutu doğrulanıyor; bozuk veya kötü niyetli yedek dosyaları yazma yapamıyor.
- Yedek okuma boyut ve değişiklik sayısıyla sınırlandırıldı.
- Windows Güvenlik (Defender) başlangıç öğeleri devre dışı bırakılamıyor.
- `.cargo/config.toml` GNU bağlayıcı ayarı korunuyor; Tauri CSP'si gevşetilmedi.

## [0.1.0] – FAZ 1: Temel Altyapı – 2026-12-24

### Eklendi

- Tauri 2 + React 19 + TypeScript + Vite + Tailwind CSS 4 tabanlı proje iskeleti.
- Koyu temalı, mor–mavi vurgulu masaüstü arayüzü: kenar çubuğu, üst çubuk, kart tabanlı sayfalar, animasyonlar, responsive yerleşim.
- Genel Bakış sayfası: Windows'tan okunan gerçek sistem bilgileri (işlemci, bellek, işletim sistemi adı/sürüm adı/derleme numarası, bilgisayar adı, kullanıcı, anlık süreç sayısı, yönetici yetkisi).
- İşletim sistemi bilgisi kayıt defterinden okunur (`ProductName`, `DisplayVersion`, `CurrentBuildNumber`, `UBR`); Windows 11 derlemeleri (22000+) doğru adla gösterilir.
- Rust backend: `get_system_info` komutu, `sysinfo` tabanlı gerçek veri toplama, Win32 belirteç sorgusuyla yönetici yetkisi tespiti, `AppError` hata türü, `spawn_blocking` ile asenkron çalışma.
- Tip güvenli IPC katmanı: `src/lib/types.ts` ↔ `src-tauri/src/models/`.
- `ErrorBoundary` ile arayüz çökme kalkanı, yükleme iskeletleri ve "tekrar dene" akışı.
- Uygulama ikonu (SVG kaynağından üretilen PNG/ICO/ICNS).
- Dokümantasyon: README, kurulum, geliştirme, özellikler, katkı rehberleri, MIT lisansı, `.gitignore`.
- GNU araç zinciri için `rust-lld` bağlayıcı yapılandırması (`.cargo/config.toml`).

### Güvenlik

- Tauri izinleri yalnızca `core:default` ile sınırlandırıldı; dosya sistemi/kabuk izni verilmedi.
- Sıkı CSP: yalnızca yerel kaynaklar ve Tauri IPC.
- Sahte veri veya çalışmayan kontrol içermez.
