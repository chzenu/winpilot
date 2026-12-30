// WinPilot – küçük ortak yardımcılar.

use std::time::{SystemTime, UNIX_EPOCH};

/// Unix epoch'tan bu yana geçen saniye.
pub fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Unix epoch'tan bu yana geçen milisaniye (canlı izleme zaman damgası için).
pub fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
