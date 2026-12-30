# Katkıda Bulunma Rehberi

WinPilot'a ilgi gösterdiğiniz için teşekkürler! Hata bildirimleri, belge düzeltmeleri, kod ve çeviri katkıları memnuniyetle karşılanır.

## Davranış kuralları

- Saygılı ve yapıcı olun; teknik eleştirileri kişiselleştirmeyin.
- Yeni özellik önermeden önce mevcut [özellik belgesini](FEATURES.md) ve [güvenlik ilkelerini](FEATURES.md#güvenlik-ilkeleri) okuyun.
- Güvenlik ilkeleriyle çelişen hiçbir değişiklik kabul edilmez.

## Hata bildirimi

GitHub Issues üzerindeki **Hata bildirimi** şablonunu kullanın. Şu bilgiler işinizi kolaylaştırır:

1. Windows sürümü ve derleme numarası (`winver`).
2. WinPilot sürümü (kenar çubuğunun altında yazar).
3. Sorunu yeniden üretme adımları.
4. Beklenen ve gerçekleşen davranış.
5. Varsa ekran görüntüsü ve `npm run tauri info` çıktısı.

Güvenlik açıkları için lütfen [`SECURITY.md`](../SECURITY.md) dosyasındaki özel bildirim akışını kullanın; herkese açık issue açmayın.

## Geliştirme ortamı

Kurulum adımları için [INSTALL.md](INSTALL.md), mimari ve kod standartları için [DEVELOPMENT.md](DEVELOPMENT.md) belgelerine bakın.

```powershell
npm ci
npm run tauri dev
```

## Değişiklik gönderme akışı

1. Depoyu çatallayın (fork) ve özellik dalı oluşturun: `git checkout -b ozellik/kisa-ad`.
2. Değişikliklerinizi küçük, odaklı commit'ler halinde yapın. Commit mesajları Türkçe veya İngilizce olabilir; ne yaptığını açıkça belirtin.
3. Göndermeden önce yerel kontrolleri çalıştırın:

   ```powershell
   npm run typecheck
   npm run build
   cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
   cargo test --manifest-path src-tauri/Cargo.toml
   ```

4. Pull request açın ve şablonu doldurun: ne değişti, neden, nasıl test edildi, ekran görüntüsü (arayüz değişikliyse).

## Kod incelemesinde arananlar

- **Gerçek işlev:** Sahte veri, rastgele değer, çalışmayan buton veya "yakında" diyen sahte özellik yok.
- **Onay ve geri alınabilirlik:** Sistem durumunu değiştiren her işlem kullanıcı onayıyla yapılır ve önceki değeri kaydeder.
- **Güvenlik:** Kayıt defteri yazmaları `changes.rs` ve allowlist üzerinden yapılır. Yedek/DB yükleri güvenilmeyen girdi olarak doğrulanır. Defender, güvenlik duvarı, Windows Update ve kritik servisler korunur.
- **Tip güvenliği:** Yeni bir Tauri komutu eklendiyse `src/lib/types.ts`, `src/lib/api.ts` ve `src-tauri/src/lib.rs` güncellenmiştir.
- **Modülerlik:** Büyük, tek sorumluluğu olmayan dosyalar yerine alanına uygun küçük modüller.
- **Hata yönetimi:** `unwrap()` yerine anlamlı `AppError` dönüşleri; kullanıcıya Türkçe, açıklayıcı mesajlar.
- **Arayüz:** Mevcut tasarım belirteçleri (`src/index.css`) kullanılır; erişilebilirlik öznitelikleri ve azaltılmış hareket desteği eksik bırakılmaz.
- **Testler:** Yeni iş kuralı veya güvenlik kontrolü için birim testi eklenir.

## Yeni modül ekleme kontrol listesi

1. `src/navigation.ts` içinde sayfayı, etiketi ve ikonu tanımlayın.
2. `src/pages/<Modül>.tsx` dosyasını oluşturun; `App.tsx` içindeki `lazy` tanımlarına ve `renderPage` anahtarına ekleyin.
3. Backend tarafında `models/`, `commands/` ve gerekirse `services/` altına ilgili modülleri ekleyin; `lib.rs` içindeki `generate_handler!` listesine kaydedin.
4. Sistem durumunu değiştiren işlemler `services/changes.rs` üzerinden geri alınabilir kayıt oluştursun.
5. `src/lib/types.ts` ve `src/lib/api.ts` dosyalarını güncelleyin.
6. Rust birim testleri ve gerekli güvenlik kontrollerini ekleyin.
7. `README.md`, `CHANGELOG.md` ve `docs/FEATURES.md` belgelerini güncelleyin.

## Lisans

Katkıda bulunarak, katkınızın [MIT Lisansı](../LICENSE) altında yayımlanmasını kabul etmiş olursunuz.
