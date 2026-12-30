// WinPilot – uygulama hata türü.
//
// Tauri komutları `Result<T, AppError>` döndürür. `AppError`, IPC üzerinden
// frontend'e düz bir metin olarak iletilir; böylece arayüz hata mesajını
// doğrudan kullanıcıya gösterebilir.

use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// İşletim sisteminden beklenen bilgi okunamadı.
    #[error("Sistem bilgisi alınamadı: {0}")]
    SystemInfo(String),

    /// Win32 API çağrısı başarısız oldu.
    #[error("Windows API hatası: {0}")]
    Windows(String),

    /// Kayıt defteri işlemi başarısız oldu.
    #[error("Kayıt defteri hatası: {0}")]
    Registry(String),

    /// Yerel veritabanı işlemi başarısız oldu.
    #[error("Veritabanı hatası: {0}")]
    Database(String),

    /// İşlem için yönetici izni gerekiyor.
    #[error("Bu işlem için yönetici izni gerekiyor. WinPilot'u yönetici olarak çalıştırın.")]
    PermissionDenied,

    /// İstenen kayıt bulunamadı.
    #[error("Kayıt bulunamadı: {0}")]
    NotFound(String),

    /// İşlem güvenlik kuralları gereği reddedildi (kritik süreç/servis vb.).
    #[error("{0}")]
    Forbidden(String),

    /// İşlem bu durumda gerçekleştirilemez.
    #[error("{0}")]
    InvalidOperation(String),

    /// Arka plan görevinde beklenmeyen bir hata oluştu.
    #[error("Beklenmeyen hata: {0}")]
    Unexpected(String),
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        AppError::Database(error.to_string())
    }
}

impl From<serde_json::Error> for AppError {
    fn from(error: serde_json::Error) -> Self {
        AppError::Unexpected(error.to_string())
    }
}
