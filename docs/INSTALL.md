# Kurulum Rehberi

Bu rehber WinPilot'u hem son kullanıcı olarak kurmayı hem de kaynaktan derlemeyi anlatır.

## 1. Sistem gereksinimleri

| Gereksinim | Ayrıntı |
| --- | --- |
| İşletim sistemi | Windows 10 (1809 veya üzeri, x64) / Windows 11 (x64) |
| WebView2 Çalışma Zamanı | Windows 11'de kurulu gelir. Windows 10'da genellikle Edge ile birlikte kuruludur; değilse [Microsoft'tan indirin](https://developer.microsoft.com/microsoft-edge/webview2/). |
| Disk alanı | Uygulama için ~15 MB; kaynaktan derleme için ~3 GB |
| Yetki | Normal kullanım için standart kullanıcı yeterlidir. Bazı işlemler (servisler, güç planı vb.) yönetici izni gerektirir; uygulama bunu önceden bildirir. |

## 2. Hazır sürümü kurma

1. GitHub deposundaki **Releases** sayfasından en güncel `WinPilot_<sürüm>_x64-setup.exe` dosyasını indirin.
2. İndirilen dosyayı çift tıklayın ve kurulum sihirbazını izleyin.
3. Kurulum tamamlandığında WinPilot Başlat menüsüne eklenir.

> Windows SmartScreen, imzasız yeni bir yayın için "Windows korumalı bilgisayarınızı korudu" uyarısı gösterebilir. **Daha fazla bilgi → Yine de çalıştır** diyerek devam edebilirsiniz. Kaynaktan kendiniz derlediyseniz bu uyarı normaldir.

### Yönetici olarak çalıştırma

WinPilot standart yetkiyle açılır ve kenar çubuğunda **Standart yetki** etiketi görünür. Yönetici izni gerektiren modülleri (servisler, güç planı gibi) kullanmadan önce uygulamayı sağ tıklayıp **Yönetici olarak çalıştır** seçeneğiyle açabilirsiniz. Uygulama içinde yönetici izni gereken her işlem öncesinde sizi bilgilendirir.

## 3. Kaynaktan derleme

### 3.1 Gerekli araçlar

| Araç | Önerilen sürüm | İndirme |
| --- | --- | --- |
| Node.js (npm ile birlikte) | 20 veya üzeri (LTS) | <https://nodejs.org> |
| Rust (rustup üzerinden) | 1.77.2 veya üzeri (kararlı) | <https://rustup.rs> |
| C derleyicisi / bağlayıcı | MSVC Build Tools **veya** MinGW-w64 GCC | Aşağıya bakın |
| WebView2 Çalışma Zamanı | Güncel | Windows 11'de hazır |
| Git | Güncel | <https://git-scm.com> |

#### MSVC araç zinciri (önerilen)

Tauri'nin Windows'ta resmi olarak desteklediği yol:

1. [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) indirin.
2. Yükleyicide **C++ ile masaüstü geliştirme** iş yükünü seçin (MSVC derleyicisi ve Windows SDK'yı içerir).
3. Rust'ın MSVC sürümünü kurun:

   ```powershell
   rustup default stable-msvc
   ```

#### GNU araç zinciri (yönetici izni olmadan alternatif)

MSVC kurulamıyorsa Rust'ın GNU hedefi MinGW-w64 GCC ile kullanılabilir:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu
rustup default stable-x86_64-pc-windows-gnu
```

- `gcc.exe`, `windres.exe` ve `ar.exe` içeren bir MinGW-w64 `bin` klasörü `PATH`'te olmalıdır (örn. [Strawberry Perl](https://strawberryperl.com) içindeki `C:\Strawberry\c\bin` veya MSYS2 `mingw64\bin`).
- Depodaki `.cargo/config.toml` dosyası bu hedef için bağlayıcı olarak `rust-lld` kullanır. Bunun nedeni bazı eski MinGW `ld` sürümlerinin Rust 1.101+ çıktısında çalışma anında çöken ikililer üretmesidir; `rust-lld` bu sorunu yaşamaz.

### 3.2 Adımlar

```powershell
git clone https://github.com/chzenu/winpilot.git
cd winpilot

npm install
npm run tauri dev
```

İlk çalıştırmada Rust bağımlılıkları indirilir ve derlenir; bu birkaç dakika sürebilir. Sonraki çalıştırmalar hızlıdır.

### 3.3 Kurulum dosyası üretme

```powershell
npm run tauri build
```

Çıktılar:

- `src-tauri/target/release/winpilot.exe` – çalıştırılabilir dosya
- `src-tauri/target/release/bundle/nsis/WinPilot_<sürüm>_x64-setup.exe` – NSIS kurulum dosyası

Yalnızca çalıştırılabilir dosyayı üretmek (kurulum paketi indirmeleri olmadan) için:

```powershell
npm run tauri build -- --no-bundle
```

## 4. Sorun giderme

| Belirti | Çözüm |
| --- | --- |
| `linker 'link.exe' not found` | MSVC Build Tools'taki C++ iş yükü kurulu değil veya `rustup default stable-msvc` seçili değil. |
| `gcc.exe not found` (GNU hedefi) | MinGW `bin` klasörünü `PATH`'e ekleyip terminali yeniden açın. |
| GNU derlemesi başarılı ama uygulama açılır açılmaz kapanıyor | `.cargo/config.toml` içindeki `linker = "rust-lld"` ayarının silinmediğinden emin olun. |
| `failed to run custom build command ... STATUS_ACCESS_VIOLATION` | Eski MinGW `ld` kullanılıyor demektir; `.cargo/config.toml` dosyasını koruyun. |
| Pencere açılıyor ama boş / "arka uca bağlanılamadı" | Uygulamayı `npm run tauri dev` ile başlatın; yalnızca `npm run dev` backend'i çalıştırmaz. |
| Pencere açılıyor ama "localhost bağlanmayı reddetti" diyor | `cargo build` (debug) veya `--features custom-protocol` olmadan alınan release derlemesi `devUrl`'i kullanır. Geliştirme için `npm run tauri dev`, üretim için `npm run tauri build -- --no-bundle` (veya `cargo build --release --features custom-protocol`) kullanın. |
| Pencere tamamen boş açılıyor | WebView2 Çalışma Zamanı'nı güncelleyin. |
| Bağlantı hataları (proxy) | `npm config set proxy ...` ve `HTTP_PROXY` / `HTTPS_PROXY` ortam değişkenlerini ayarlayın. |

Sorun devam ederse [GitHub Issues](../../issues) üzerinden hata kaydı açın; `npm run tauri info` çıktısını eklemek işinizi kolaylaştırır.
