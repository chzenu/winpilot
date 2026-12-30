# Geliştirme Rehberi

Bu belge WinPilot kod tabanının yapısını, kullanılan desenleri ve yeni özellik eklerken uyulması gereken kuralları anlatır.

## 1. Hızlı başlangıç

```powershell
npm ci
npm run tauri dev        # uygulamayı backend + arayüz ile başlat
```

Yalnızca arayüz üzerinde çalışmak için `npm run dev` kullanılabilir; ancak bu durumda Tauri komutları çağrılamaz ve arayüz "arka uca bağlanılamadı" mesajı gösterir. Bu davranış bilinçlidir: arayüz asla sahte veri göstermez.

### Sık kullanılan komutlar

| Komut | Ne yapar |
| --- | --- |
| `npm run dev` | Vite geliştirme sunucusu (`http://localhost:1420`) |
| `npm run tauri dev` | Tauri penceresi + Vite + Rust (debug) |
| `npm run typecheck` | TypeScript tip denetimi (`tsc --noEmit`) |
| `npm run build` | Tip denetimi + arayüz üretim derlemesi (`dist/`) |
| `npm run tauri build` | Release derlemesi + NSIS kurulum dosyası |
| `npm run tauri build -- --no-bundle` | Yalnızca `winpilot.exe` |
| `cargo check --manifest-path src-tauri/Cargo.toml` | Hızlı Rust denetimi |
| `cargo test --manifest-path src-tauri/Cargo.toml` | Rust testleri |
| `cargo fmt --manifest-path src-tauri/Cargo.toml` | Rust biçimlendirme |
| `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` | Rust lint |
| `cargo build --release --features custom-protocol --manifest-path src-tauri/Cargo.toml` | Elle üretim derlemesi (`dist/` önceden derlenmiş olmalı) |

> **Önemli:** `custom-protocol` özelliği olmadan yapılan her derleme geliştirme URL'ine (`http://localhost:1420`) bağlanmaya çalışır. `npm run tauri dev` Vite sunucusunu otomatik başlatır; `npm run tauri build` ise `custom-protocol` özelliğini kendisi etkinleştirir. Üretim ikilisini elle derlerken `--features custom-protocol` bayrağını unutmayın.

## 2. Araç zinciri notları

- **MSVC (önerilen):** `rustup default stable-msvc` + Visual Studio Build Tools (C++ iş yükü).
- **GNU alternatifi:** `rustup default stable-x86_64-pc-windows-gnu` + MinGW-w64 GCC (`gcc`, `windres`). Depodaki `.cargo/config.toml`, `x86_64-pc-windows-gnu` hedefi için `linker = "rust-lld"` ayarını içerir; bu ayar yalnızca GNU hedefini etkiler ve eski MinGW `ld` sürümlerinin ürettiği çalışma anında çöken ikilileri önler.
- **Sürümler:** Rust 1.77.2+ (Tauri 2 minimumu), Node 20+.
- **CI:** GitHub Actions üzerinde Windows runner'da frontend (`typecheck`, `build`) ve backend (`fmt --check`, `clippy -D warnings`, `test --locked`) ayrı işlerde çalışır.

## 3. Klasör yapısı ve sorumluluklar

```
src/
├── main.tsx                 React kökü
├── App.tsx                  Sayfa durumu, sistem bilgisi yükleme, tembel sayfa yükleme
├── navigation.ts            Sayfa kimlikleri, etiketler, ikonlar
├── index.css                Tailwind v4 teması (@theme), temel stiller, yardımcı sınıflar
├── lib/
│   ├── api.ts               Tauri `invoke` sarmalayıcıları (tek IPC kapısı)
│   ├── types.ts             Backend modellerinin TS karşılıkları
│   ├── format.ts            Sayı/bellek biçimlendirme, hata mesajı dönüştürme
│   └── cn.ts                Sınıf adı birleştirme
├── components/
│   ├── layout/              AppShell, Sidebar, Topbar
│   ├── ui/                  Button, Card, Badge, StatCard, ConfirmDialog, Toggle, Notice…
│   ├── BrandMark.tsx        SVG amblem
│   └── ErrorBoundary.tsx    Çizim hatalarında kurtarma ekranı
└── pages/                   Modül ekranları (React.lazy ile yüklenir)

src-tauri/
├── src/
│   ├── main.rs              Masaüstü giriş noktası (Windows'ta konsolsuz)
│   ├── lib.rs               Tauri kurulumu, AppState ve komut kaydı
│   ├── error.rs             AppError (serileştirilebilir hata türü)
│   ├── commands/            Tauri komutları; her alan için ayrı modül
│   ├── models/              IPC veri modelleri
│   ├── platform/            Win32'ye özgü düşük seviyeli kod
│   └── services/            İş kuralları, DB, değişiklik motoru, yedekler
├── capabilities/default.json  İzinler (en az yetki)
└── tauri.conf.json          Pencere, CSP, paketleme ayarları
```

## 4. Katmanlar arası iletişim (tip güvenli IPC)

1. **Model:** `src-tauri/src/models/...` altında `#[derive(Serialize)]` + `#[serde(rename_all = "camelCase")]` yapısı tanımlayın.
2. **Komut:** `src-tauri/src/commands/...` altında `#[tauri::command]` fonksiyonu yazın; dönüş tipi `Result<T, AppError>` olsun. Bloklayıcı işleri `commands::monitor::blocking` (`spawn_blocking`) ile yürütün.
3. **Kayıt:** Komutu `src-tauri/src/lib.rs` içindeki `tauri::generate_handler![...]` listesine ekleyin.
4. **İzin:** Komutlar özel izin gerektirmez; yalnızca Tauri çekirdek eklentileri izin ister. Yeni bir eklenti/izin eklerken `capabilities/default.json` dosyasını en az yetkiyle güncelleyin.
5. **TypeScript tipi:** `src/lib/types.ts` içine Rust yapısının birebir karşılığını ekleyin (camelCase alan adları).
6. **API sarmalayıcısı:** `src/lib/api.ts` içine `invoke<T>("komut_adi", argümanlar)` sarmalayıcısı ekleyin. Bileşenler doğrudan `invoke` çağırmaz.

### Değişiklik motoru ve güvenlik kuralları

Sistem durumunu değiştiren tüm yollar `src-tauri/src/services/changes.rs` üzerinden geçmelidir:

- `apply_registry`: hedefin allowlist'te olduğunu, değer türünün/boyutunun geçerli olduğunu doğrular; önceki değeri okur; aynı hedefe ait bekleyen kaydı birleştirir veya kullanıcı ilk duruma döndürdüyse kapatır.
- `apply_power_plan` ve `apply_service_start_type`: aynı birleştirme mantığını uygular.
- `undo_change` / `undo_all`: kayıtlı yükü allowlist ve tür doğrulamasından geçirerek geri yazar.
- `reapply_payload`: yedekten gelen yükü taze bir geri alma kaydı olarak yeniden uygular.

Allowlist iki yerden beslenir:

- `services/tweaks.rs::allows_registry_target` — tüm ince ayar işlemlerinin `(hive, path, name)` üçlüleri,
- `services/startup.rs::allows_registry_target` — onaylı `StartupApproved` yolları.

Ayrıca `HKCU\Software\WinPilot\*` altındaki WinPilot'a özel anahtarlara izin verilir. Yeni bir kayıt defteri hedefi eklendiğinde allowlist otomatik olarak güncellenir; allowlist dışındaki bir yolu doğrudan `registry::set_raw` ile yazmayın.

### Örnek iskelet

```rust
// src-tauri/src/models/metrics.rs
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CpuSample {
    pub usage_percent: f32,
    pub logical_cores: usize,
}
```

```rust
// src-tauri/src/commands/metrics.rs
#[tauri::command]
pub async fn get_cpu_sample() -> Result<CpuSample, AppError> {
    crate::commands::monitor::blocking(sample_cpu).await
}
```

```ts
// src/lib/types.ts
export interface CpuSample {
  usagePercent: number;
  logicalCores: number;
}
```

```ts
// src/lib/api.ts
export function getCpuSample(): Promise<CpuSample> {
  return invoke<CpuSample>("get_cpu_sample");
}
```

### Yeni ince ayar ekleme

1. `src-tauri/src/services/tweaks.rs` içindeki `TWEAKS` dizisine yeni bir `TweakDef` ekleyin (`on` değeri ayar uygulandığında yazılacak değer, `off` Windows varsayılanıdır).
2. `group` değerini `group_label` ve arayüzdeki `GROUP_ORDER` ile eşleştirin.
3. Ayarlar gerçek durumdan okunur; ek bir "applied" bayrağı tutulmaz.
4. `catalog_ids_are_unique_and_complete` testi katalog bütünlüğünü doğrular.
5. Gerekirse `docs/FEATURES.md` tablosunu güncelleyin.

## 5. Kod standartları

### Rust

- Modül başına tek sorumluluk; büyük ve karmaşık tek dosyalardan kaçının.
- `unsafe` yalnızca `platform/` altında, gerekçe yorumuyla ve dar kapsamda kullanılır.
- Kullanıcıya dönen hata mesajları Türkçe ve eyleme dönük olmalıdır.
- `unwrap()` / `expect()` yalnızca gerçekten imkânsız durumlarda kullanılır; kullanıcı girdisine ve sistem çağrılarına asla.
- Uzun süren işler (süreç listesi, servis numaralandırma, kayıt defteri) asenkron komutlarda `spawn_blocking` ile yürütülür.
- Başlangıç hatalarında konsolsuz derlemede sessiz kapanmak yerine `platform::show_error_dialog` kullanılır.

### TypeScript / React

- Fonksiyon bileşenleri + hook'lar; sınıf bileşeni yalnızca `ErrorBoundary` gibi zorunlu durumlarda.
- `strict`, `noUnusedLocals`, `noUncheckedIndexedAccess` açıktır; `any` kullanılmaz.
- Bileşenler `src/components/ui` (yeniden kullanılabilir) ve `src/pages` (ekranlar) olarak ayrılır.
- Sayfalar `App.tsx` içinde `React.lazy` ile yüklenir; yeni sayfa eklerken bu deseni izleyin.
- Sınıf adları `cn()` ile birleştirilir; renkler ve gölgeler `src/index.css` içindeki `@theme` belirteçlerinden gelir (`bg-ink-850`, `text-mist-400`, `border-violet-500/25`…).
- Sahte veri, rastgele sayı veya çalışmayan buton **kesinlikle yasaktır**.
- Erişilebilirlik: ikon butonlarında `aria-label`, dekoratif öğelerde `aria-hidden`, gezinmede `aria-current`, diyaloglarda odak tuzağı ve `aria-modal`.

## 6. Tasarım sistemi

Tüm belirteçler `src/index.css` içindeki `@theme` bloğunda tanımlıdır (Tailwind CSS v4):

| Belirteç | Kullanım |
| --- | --- |
| `ink-950 … ink-600` | Obsidyen/lacivert yüzeyler ve kenarlıklar |
| `mist-50 … mist-500` | Metin tonları |
| `violet-300 … violet-600` | Ana mor vurgu |
| `azure-300 … azure-600` | Mavi vurgu |
| `mint-300/400`, `amber-300/400`, `rose-300/400` | Başarı, uyarı, hata |
| `glass-card`, `glass-soft`, `glass-card-hover` | Cam panel yüzeyleri |
| `hero-mesh`, `hero-sheen`, `text-gradient`, `ring-glow` | Hero ve vurgu efektleri |
| `field`, `segmented`, `segmented-item`, `eyebrow`, `surface-inset` | Form ve gezinme yardımcı sınıfları |

Yeni renk eklemek yerine mevcut belirteçleri kullanmayı tercih edin. Animasyonlar `prefers-reduced-motion` desteğine saygılıdır.

## 7. Güvenlik kuralları (kod incelemesinde aranır)

- Defender, güvenlik duvarı, Windows Update ve kritik servisleri değiştiren kod **kabul edilmez**.
- Kullanıcı onayı olmadan sistem durumu değiştiren hiçbir komut yazılmaz; her değişiklik öncesi mevcut değer kaydedilir.
- Kayıt defteri yazmaları `changes.rs` ve allowlist üzerinden yapılır; allowlist dışı hedefler reddedilir.
- Yedek dosyaları ve DB yükleri güvenilmeyen girdi olarak ele alınır (boyut, tür, hedef doğrulaması).
- Kabuk komutları (`cmd`, `powershell`) kullanılmaz; doğrudan Win32 API veya kayıt defteri API'si tercih edilir.
- Silme işlemleri yalnızca WinPilot'un kendi veri klasöründe ve doğrulanmış dosya adlarıyla yapılır.
- Tauri CSP'si gevşetilmez; yeni izinler gerekçesiyle birlikte PR'da açıklanır.

## 8. Test ve sürüm disiplini

1. Her katkıda `npm run typecheck`, `npm run build`, `cargo fmt --check`, `cargo clippy -- -D warnings` ve `cargo test` temiz geçmelidir.
2. Sürüm numarası `package.json`, `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json` ve `CHANGELOG.md` arasında tutarlı tutulur.
3. Sürüm tag'i (`v0.2.0` gibi) push edildiğinde `.github/workflows/release.yml` Windows NSIS kurulum paketini üretir ve taslak GitHub sürümüne ekler.
