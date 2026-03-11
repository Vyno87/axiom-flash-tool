// Axiom Flasher Tools - Engine Core Module

pub mod comm;
pub mod security;
pub mod mtk;
pub mod qcom;
pub mod samsung;
pub mod apple;
pub mod spd;
pub mod rockchip;
pub mod allwinner;
pub mod supabase;
pub mod models;
pub mod utils;
pub mod firmware;
pub mod loaders;
pub mod sniffer;
pub mod telemetry;
pub mod stress;
pub mod seeding;
pub mod ai;
pub mod bootloader;
pub mod rooting;
pub mod avb;

// Re-export main types
pub use comm::{detect_mtk_device, detect_qcom_device, detect_usb_device, detect_spd_device, detect_rockchip_device, detect_allwinner_device};
pub use mtk::MtkBromEngine;
pub use qcom::QualcomEngine;
pub use samsung::SamsungOdinEngine;
pub use apple::AppleDfuEngine;
pub use spd::SpdEngine;
pub use rockchip::RockchipEngine;
pub use allwinner::AllwinnerEngine;
pub use firmware::analyze_firmware;
pub use security::{SecurityManager, SecureWipe};
pub use loaders::LoaderManager;
pub use models::ModelDatabase;
pub use supabase::SupabaseClient;
pub use sniffer::ProtocolSniffer;
pub use telemetry::TelemetryManager;
pub use stress::StressTestEngine;
pub use seeding::CloudSeeder;

use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct ProgressPayload {
    pub level: String,
    pub message: String,
    pub progress: f32,
}
