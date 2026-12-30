// WinPilot – Tauri komutları (frontend'in çağırabildiği backend uçları).
//
// Ağır veya kilit alan işler `spawn_blocking` ile ayrı iş parçacıklarına
// taşınır; böylece arayüz hiçbir zaman donmaz.

pub mod monitor;
pub mod processes;
pub mod restore;
pub mod services;
pub mod startup;
pub mod system;
pub mod tweaks;
