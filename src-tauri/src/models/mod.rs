// WinPilot – frontend'e gönderilen veri modelleri.
//
// Her model `#[serde(rename_all = "camelCase")]` kullanır; frontend'deki
// TypeScript tipleri (`src/lib/types.ts`) bu yapılarla birebir eşleşir.

pub mod history;
pub mod monitor;
pub mod processes;
pub mod services;
pub mod startup;
pub mod system;
pub mod tweaks;
