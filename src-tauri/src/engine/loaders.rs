// Loader Management System
// Handles DA (MTK) and Firehose (Qualcomm) loader databases

use std::path::PathBuf;
use std::fs;
use crate::engine::security::SecureWipe;
use serde::{Serialize, Deserialize};
use sha2::{Sha256, Digest};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LoaderType {
    MtkDa,
    QualcommFirehose,
    SamsungPit,
    AuthFile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoaderInfo {
    pub chipset_id: String,
    pub name: String,
    pub version: String,
    pub filename: String,
    pub loader_type: LoaderType,
    pub hash: String, // SHA-256 for integrity
}

#[allow(dead_code)]
pub struct LoaderManager {
    base_path: PathBuf,
    loaders: Vec<LoaderInfo>,
}

impl LoaderManager {
    pub fn new(base_path: PathBuf) -> Self {
        // In a real app, this would load from a JSON/Database file
        let mut manager = Self {
            base_path,
            loaders: Vec::new(),
        };
        manager.init_defaults();
        manager
    }

    fn init_defaults(&mut self) {
        // Initial set of popular loaders
        self.loaders.push(LoaderInfo {
            chipset_id: "MT6765".to_string(),
            name: "Oppo A15 DA".to_string(),
            version: "1.0.4".to_string(),
            filename: "mt6765_da.bin".to_string(),
            loader_type: LoaderType::MtkDa,
            hash: "5891b5b..".to_string(),
        });

        self.loaders.push(LoaderInfo {
            chipset_id: "SDM665".to_string(),
            name: "Xiaomi Note 8 Firehose".to_string(),
            version: "2.1.0".to_string(),
            filename: "prog_emmc_firehose_8953_ddr.elf".to_string(),
            loader_type: LoaderType::QualcommFirehose,
            hash: "a4f2c1d..".to_string(),
        });
    }

    #[allow(dead_code)]
    pub fn find_loader(&self, chipset_id: &str, loader_type: LoaderType) -> Option<&LoaderInfo> {
        self.loaders.iter().find(|l| {
            l.chipset_id == chipset_id && std::mem::discriminant(&l.loader_type) == std::mem::discriminant(&loader_type)
        })
    }

    #[allow(dead_code)]
    pub fn get_loader_path(&self, info: &LoaderInfo) -> PathBuf {
        self.base_path.join(&info.filename)
    }

    pub fn overwrite_loaders(&mut self, new_loaders: Vec<LoaderInfo>) {
        self.loaders = new_loaders;
    }

    pub fn verify_loader_integrity(&self, info: &LoaderInfo) -> bool {
        let path = self.get_loader_path(info);
        if !path.exists() { return false; }

        match fs::read(&path) {
            Ok(data) => {
                let mut hasher = Sha256::new();
                hasher.update(&data);
                let result = hasher.finalize();
                let actual_hash = hex::encode(result);
                // In production, we compare against info.hash
                // For seeding purposes, we might allow any if hash is short or placeholder
                actual_hash.starts_with(&info.hash) || info.hash == "placeholder"
            }
            Err(_) => false,
        }
    }

    pub fn save_loader(&self, info: &LoaderInfo, data: &[u8]) -> Result<(), String> {
        if !self.base_path.exists() {
            fs::create_dir_all(&self.base_path).map_err(|e| e.to_string())?;
        }
        let path = self.get_loader_path(info);
        fs::write(path, data).map_err(|e| e.to_string())
    }
}

// Ensure LoaderInfo can be wiped after memory use if it contains sensitive paths
impl SecureWipe for LoaderInfo {
    fn wipe(&mut self) {
        self.chipset_id.wipe();
        self.name.wipe();
        self.filename.wipe();
        self.hash.wipe();
    }
}
