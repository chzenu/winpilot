## Ne değişti?

<!-- Kısa ve açık bir özet verin. -->

## Neden?

<!-- Çözdüğü sorun veya bağlantılı issue: Fixes #123 -->

## Nasıl test edildi?

- [ ] `npm run typecheck`
- [ ] `npm run build`
- [ ] `cargo fmt --manifest-path src-tauri/Cargo.toml -- --check`
- [ ] `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml`

<!-- Ek test adımları, ekran görüntüsü veya notlar. -->

## Kontrol listesi

- [ ] Sahte veri, rastgele değer veya çalışmayan kontrol eklemedim.
- [ ] Sistem durumunu değiştiren işlemler kullanıcı onayıyla çalışıyor ve geri alınabilir kayıt oluşturuyor.
- [ ] Yeni Tauri komutu eklendiyse `src/lib/types.ts`, `src/lib/api.ts` ve `src-tauri/src/lib.rs` güncellendi.
- [ ] Güvenlik ilkeleriyle çelişen bir değişiklik yok (Defender, güvenlik duvarı, Windows Update ve kritik servisler korunuyor).
- [ ] Arayüz değişikliyse ekran görüntüsü veya kısa açıklama eklendi.
