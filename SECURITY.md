# Güvenlik Politikası

## Desteklenen sürümler

| Sürüm | Güvenlik güncellemesi |
| --- | --- |
| 0.2.x | ✅ Destekleniyor |
| < 0.2.0 | ❌ Desteklenmiyor |

## Güvenlik açığı bildirimi

Lütfen güvenlik açıklarını herkese açık GitHub issue'su olarak **bildirmeyin**. Bunun yerine depodaki **Security → Report a vulnerability** (özel güvenlik danışma bildirimi) akışını kullanın veya bakımcıya doğrudan ulaşın.

Bildiriminizde şunları eklemeye çalışın:

- Etkilenen WinPilot sürümü ve Windows sürümü/derlemesi,
- Açığın etkisi ve saldırı senaryosu,
- Yeniden üretme adımları veya kavram kanıtı (PoC),
- Varsa önerdiğiniz düzeltme.

## Güvenlik modeli

WinPilot yerel bir masaüstü uygulamasıdır; ağ üzerinden veri göndermez, dışarıdan komut kabul etmez ve Tauri izinlerini `core:default` ile sınırlar. Yine de aşağıdaki sınıflar güvenlik açığı olarak değerlendirilir:

- Kayıt defteri, servis veya süreç işlemlerinde korumalı hedeflerin (Defender, güvenlik duvarı, Windows Update, çekirdek servisler/süreçler) atlatılabilmesi,
- Yedek dosyaları veya yerel veritabanı üzerinden izin verilen ayar yolları dışına yazılabilmesi,
- Komut enjeksiyonu, yol geçişi (path traversal) veya yetkisiz dosya erişimi,
- Arayüzde XSS veya CSP atlatma.

## Sorumlu açıklama

Bildirilen açıklar en kısa sürede incelenir; düzeltme yayınlanana kadar ayrıntıların gizli tutulmasını rica ederiz. Katkılarınız için teşekkürler.
