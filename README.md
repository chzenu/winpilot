# WinPilot

> Windows 10 ve 11 için açık kaynaklı, yerel çalışan performans izleme ve sistem yönetimi merkezi. Rust + Tauri 2 + React 19 ile geliştirildi.

[![CI](https://github.com/chzenu/winpilot/actions/workflows/ci.yml/badge.svg?branch=main)](../../actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-8b5cf6.svg)](LICENSE)
[![Tauri 2](https://img.shields.io/badge/Tauri-2-3b82f6.svg)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-stable-8b5cf6.svg)](https://www.rust-lang.org)
[![React 19](https://img.shields.io/badge/React-19-3b82f6.svg)](https://react.dev)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-3b82f6.svg)](#)

**WinPilot**, Windows bilgisayarınızı yavaşlatan arka plan süreçlerini, başlangıç programlarını, gereksiz servisleri ve güvenli biçimde yönetilebilen sistem ayarlarını tek bir modern kontrol merkezinden yönetmenizi sağlar. Tüm veriler Windows'tan gerçek zamanlı okunur; hiçbir optimizasyon sizin onayınız olmadan uygulanmaz ve **değiştirilen her ayarın önceki değeri geri alınmak üzere saklanır.**

> **Durum: v0.2.0 — tüm modüller etkin.** Canlı izleme, arka plan ve başlangıç yöneticisi, servis yöneticisi, tek tık optimizasyon, ince ayarlar, Oyun Modu, güç planları, SQLite geçmiş ve JSON yedekleme/geri yükleme çalışır durumdadır.

---

## İçindekiler

- [Öne çıkanlar](#öne-çıkanlar)
- [Ekran görüntüleri](#ekran-görüntüleri)
- [Modüller](#modüller)
- [Teknoloji yığını](#teknoloji-yığını)
- [Kurulum](#kurulum)
- [Geliştirme](#geliştirme)
- [Mimari](#mimari)
- [Sürüm geçmişi](#sürüm-geçmişi)
- [Güvenlik ilkeleri](#güvenlik-ilkeleri)
- [Katkıda bulunma](#katkıda-bulunma)
- [Lisans](#lisans)

---

## Öne çıkanlar

- **Gerçek veriler:** CPU, bellek, GPU, disk, süreçler, servisler ve ayarlar doğrudan Windows API'leri, kayıt defteri ve `sysinfo` üzerinden okunur. Sahte veri, rastgele "sağlık puanı" veya çalışmayan buton yoktur.
- **Onay olmadan değişiklik yok:** Sistem durumunu değiştiren her işlem açıklama, beklenen fayda ve olası yan etkilerle birlikte onay penceresi gösterir.
- **Geri alınabilirlik:** Kayıt defteri, güç planı ve servis başlangıç türü değişikliklerinin önceki değeri yerel SQLite veritabanına yazılır. Aynı ayar birden fazla kez değiştirilirse kayıtlar birleştirilir ve ilk başlangıç durumu korunur; tek tıkla veya toplu olarak geri alınabilir.
- **Yedekleme:** Bekleyen değişiklikler atomik yazılan JSON yedeklerine kaydedilir; yedekten geri yükleme taze geri alma kayıtları oluşturur.
- **Açıklanabilirlik:** Her ince ayar ne yaptığını, faydasını, yan etkisini ve yönetici izni gerekip gerekmediğini açıklar.
- **Güvenlik önceliği:** Windows Defender, güvenlik duvarı, Windows Update ve zorunlu çekirdek servisleri/süreçleri kilitlidir. Yazma işlemleri yalnızca izin verilen kayıt defteri yollarına yapılabilir.
- **Yerel ve çevrimdışı:** Ağ üzerinden veri gönderilmez, telemetri toplanmaz; Tauri izinleri `core:default` ile sınırlıdır ve sıkı CSP kullanılır.
- **Modern masaüstü arayüzü:** Obsidyen-aurora teması, cam paneller, canlı grafikler, sayfa bazlı kod bölme, erişilebilir odak yönetimi ve azaltılmış hareket desteği.

## Ekran görüntüleri

> Görsellerdeki tüm sistem değerleri **demo verileridir**; gerçek bilgisayar adı, kullanıcı adı veya donanım bilgisi içermez.

| Genel Bakış | Tek Tık Optimizasyon |
| --- | --- |
| ![Genel Bakış](docs/screenshots/dashboard.png) | ![Tek Tık Optimizasyon](docs/screenshots/optimize.png) |
| **Arka Plan** | **Başlangıç** |
| ![Arka Plan](docs/screenshots/background.png) | ![Başlangıç](docs/screenshots/startup.png) |
| **Servisler** | **Oyun Modu** |
| ![Servisler](docs/screenshots/services.png) | ![Oyun Modu](docs/screenshots/gaming.png) |
| **İnce Ayarlar** | **Geri Yükleme** |
| ![İnce Ayarlar](docs/screenshots/tweaks.png) | ![Geri Yükleme](docs/screenshots/restore.png) |

Görsel ekleme kuralları için [`docs/screenshots/README.md`](docs/screenshots/README.md) dosyasına bakın.

## Modüller

| Modül | Neler yapar? |
| --- | --- |
| **Genel Bakış** | Canlı CPU/bellek grafiği, çekirdek başına yük, GPU ve disk sayaçları, en çok bellek kullanan süreçler, gerçek sistem bilgileri ve hızlı eylemler. |
| **Tek Tık Optimizasyon** | Güvenli ve varsayılan olarak seçili önerileri gözden geçirip onaylayarak tek seferde uygulama; kısmi hataları raporlama. |
| **Arka Plan** | Gerçek CPU/bellek/kullanıcı/yol bilgisiyle süreç listesi, arama, filtre, sıralama, canlı yenileme ve onaylı sonlandırma. Kritik sistem/güvenlik süreçleri kilitlidir. |
| **Başlangıç** | Kayıt defteri `Run`/`Run32` anahtarları ve Başlangıç klasörlerindeki öğeler; dosya silmeden Windows Başlangıç Onayı ile açma/kapatma. Defender başlangıç öğeleri korunur. |
| **Servisler** | Win32 servislerini durum, başlangıç türü, hesap ve açıklamayla listeleme; başlatma/durdurma ve geri alınabilir başlangıç türü değişikliği. Zorunlu, güvenlik ve güncelleme servisleri kilitlidir. |
| **Oyun Modu** | Game DVR arka plan yakalamayı kapatma, bildirimleri susturma ve varsa en yüksek performanslı güç planına (Nihai/Yüksek performans) geçme; kapatınca önceki güç planına dönme. |
| **İnce Ayarlar** | Gizlilik/telemetri, performans/arka plan, görünüm/masaüstü ve oyun/odak kategorilerinde 15 açıklamalı, geri alınabilir ayar; güç planı seçimi. |
| **Geri Yükleme** | Bekleyen değişiklikleri tek tek veya toplu geri alma, JSON yedeği oluşturma/geri yükleme/silme ve işlem geçmişi. |

Ayrıntılı açıklamalar: [`docs/FEATURES.md`](docs/FEATURES.md)

## Teknoloji yığını

| Katman | Teknoloji |
| --- | --- |
| Backend | Rust (stable), Tauri 2, Tokio, Serde, SQLite (`rusqlite`, bundled), `sysinfo`, `windows-sys`, `winreg` |
| Frontend | React 19, TypeScript, Vite, Tailwind CSS 4, Lucide Icons, Recharts |
| Platform | Windows 10 (1809+) / Windows 11, x64 |

## Kurulum

Kullanıcılar için ayrıntılı adımlar: [`docs/INSTALL.md`](docs/INSTALL.md)

### Hazır sürüm

1. GitHub deposundaki **Releases** sayfasından en güncel `WinPilot_<sürüm>_x64-setup.exe` dosyasını indirin.
2. Kurulum sihirbazını izleyin.
3. Yönetici izni gerektiren işlemler (tüm kullanıcılar başlangıcı, servis yönetimi, telemetri ilkesi) için WinPilot'u **Yönetici olarak çalıştır** ile açabilirsiniz. Uygulama standart yetkiyle de açılır ve yetki durumunu arayüzde gösterir.

### Kaynaktan derleme

Ön koşullar: Windows 10/11, [Node.js](https://nodejs.org) 20+, [Rust](https://rustup.rs) (MSVC araç zinciri önerilir), WebView2 Çalışma Zamanı (Windows 11'de hazır gelir).

```powershell
git clone https://github.com/chzenu/winpilot.git
cd winpilot
npm ci
npm run tauri dev      # geliştirme
npm run tauri build    # NSIS kurulum dosyası üretimi
```

> GNU araç zinciriyle (`x86_64-pc-windows-gnu`) derleme yapacaksanız `.cargo/config.toml` dosyası `rust-lld` bağlayıcısını zaten ayarlar. Ayrıntılar: [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md).

## Geliştirme

Mimari, kod standartları ve yeni komut/ayar ekleme rehberi: [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md)

```powershell
npm run dev            # yalnızca arayüz (tarayıcıda, backend olmadan)
npm run typecheck      # TypeScript tip denetimi
npm run build          # tip denetimi + arayüz üretim derlemesi
npm run tauri dev      # uygulamayı backend ile birlikte çalıştır
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
```

## Mimari

```
winpilot/
├── .github/                     # CI, sürüm yayını, issue/PR şablonları, Dependabot
├── src/                         # React + TypeScript arayüzü
│   ├── components/
│   │   ├── layout/              # AppShell, Sidebar, Topbar
│   │   ├── ui/                  # Button, Card, Badge, StatCard, ConfirmDialog…
│   │   ├── BrandMark.tsx
│   │   └── ErrorBoundary.tsx
│   ├── lib/                     # api.ts (tipli IPC), types.ts, format.ts, cn.ts
│   ├── pages/                   # Modül sayfaları (tembel yüklenir)
│   ├── navigation.ts            # Sayfa kimlikleri, etiketler, ikonlar
│   ├── App.tsx                  # Durum yönetimi ve sayfa yönlendirme
│   ├── main.tsx
│   └── index.css                # Tailwind v4 teması ve tasarım belirteçleri
├── src-tauri/                   # Rust backend
│   ├── src/
│   │   ├── commands/            # Tauri komutları (frontend'in çağırdığı uçlar)
│   │   ├── models/              # IPC veri modelleri (TS tipleriyle eşleşir)
│   │   ├── platform/            # Win32: kayıt defteri, servisler, güç planları
│   │   ├── services/            # İş kuralları, DB, değişiklik motoru, yedekler
│   │   ├── error.rs             # Ortak AppError türü
│   │   ├── lib.rs               # Tauri kurulumu ve komut kaydı
│   │   └── main.rs
│   ├── capabilities/            # Tauri izinleri (en az yetki)
│   ├── icons/
│   ├── tauri.conf.json
│   └── Cargo.toml
├── docs/                        # Kurulum, geliştirme, özellikler, katkı rehberleri
├── SECURITY.md                  # Güvenlik politikası ve sorumlu bildirim
├── CHANGELOG.md
└── .cargo/config.toml           # GNU hedefi için rust-lld bağlayıcı ayarı
```

Frontend ile backend arasındaki iletişim tip güvenlidir: Rust tarafındaki `#[serde(rename_all = "camelCase")]` modelleri `src/lib/types.ts` içindeki TypeScript arayüzleriyle birebir eşleşir; tüm çağrılar `src/lib/api.ts` üzerinden geçer.

## Sürüm geçmişi

| Sürüm | Kapsam | Durum |
| --- | --- | --- |
| **v0.2.0** | Tüm modüller, güvenlik sertleştirmesi, yeni arayüz, CI/sürüm otomasyonu, testler, dokümantasyon | ✅ Yayında |
| **v0.1.0** | Proje iskeleti, Tauri 2 + React, gerçek sistem bilgileri | ✅ Arşiv |

Ayrıntılar: [`CHANGELOG.md`](CHANGELOG.md)

## Güvenlik ilkeleri

WinPilot **asla** aşağıdakileri geliştirmez veya uygulamaz:

- Windows Defender'ı kapatmak
- Güvenlik duvarını devre dışı bırakmak
- Windows Update'i devre dışı bırakmak
- Kritik Windows servislerini veya süreçlerini sonlandırmak
- Sistem veya kullanıcı dosyalarını otomatik silmek
- Güvenlik önlemlerini aşmak ya da gizli, izinsiz sistem değişiklikleri yapmak

Ek güvenlik önlemleri:

- Kayıt defteri yazmaları yalnızca tanımlı ince ayarlar, onaylı başlangıç yolları ve WinPilot'un kendi HKCU anahtarıyla sınırlıdır (allowlist).
- Yedek dosyaları ad doğrulaması, boyut/değişiklik sayısı sınırı ve hedef allowlist denetiminden geçer; yazımlar atomik yapılır.
- Tauri izinleri `core:default` ile sınırlıdır; CSP yalnızca yerel kaynaklara ve IPC'ye izin verir.
- Yönetici izni gereken işlemler öncesinde kullanıcı bilgilendirilir; uygulama kendini gizlice yükseltmez.

Açık bildirimi için [`SECURITY.md`](SECURITY.md) dosyasına bakın. Ayrıntılar: [`docs/FEATURES.md`](docs/FEATURES.md#güvenlik-ilkeleri).

## Katkıda bulunma

Katkılar memnuniyetle karşılanır. Lütfen önce [`docs/CONTRIBUTING.md`](docs/CONTRIBUTING.md) dosyasını okuyun. Hata ve öneriler için GitHub issue şablonlarını kullanabilirsiniz.

## Lisans

[MIT](LICENSE) © 2026 WinPilot Contributors
