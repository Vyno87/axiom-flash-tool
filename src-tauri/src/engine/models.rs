// Model Metadata System
// Maps Brands and Models to Chipsets and Operations

use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelInfo {
    pub brand: String,
    pub name: String,
    pub chipset: String,
    pub operations: Vec<String>, // ["reset-frp", "unlock-bootloader", "auth-bypass"]
}

pub struct ModelDatabase {
    models: Vec<ModelInfo>,
}

impl ModelDatabase {
    pub fn new() -> Self {
        let mut db = Self { models: Vec::new() };
        db.init_defaults();
        db
    }

    fn init_defaults(&mut self) {
        // Oppo
        self.models.push(ModelInfo {
            brand: "Oppo".to_string(),
            name: "A15 (CPH2185)".to_string(),
            chipset: "MT6765".to_string(),
            operations: vec!["reset-frp".to_string(), "format-data".to_string()],
        });

        // Xiaomi
        self.models.push(ModelInfo {
            brand: "Xiaomi".to_string(),
            name: "Redmi Note 8 (Ginkgo)".to_string(),
            chipset: "SDM665".to_string(),
            operations: vec!["reset-frp".to_string(), "mi-account-bypass".to_string()],
        });

        // Samsung
        self.models.push(ModelInfo {
            brand: "Samsung".to_string(),
            name: "Galaxy A10s (SM-A107)".to_string(),
            chipset: "MT6762".to_string(),
            operations: vec!["reset-frp".to_string()],
        });

        // Generics
        self.models.push(ModelInfo {
            brand: "Generic".to_string(),
            name: "MediaTek Generic (BROM)".to_string(),
            chipset: "MTK_GENERIC".to_string(),
            operations: vec!["reset-frp".to_string(), "format-data".to_string(), "auth-bypass".to_string(), "read-info".to_string()],
        });
        self.models.push(ModelInfo {
            brand: "Generic".to_string(),
            name: "Qualcomm Generic (EDL)".to_string(),
            chipset: "QCOM_GENERIC".to_string(),
            operations: vec!["reset-frp".to_string(), "format-data".to_string(), "read-info".to_string()],
        });
        self.models.push(ModelInfo {
            brand: "Samsung".to_string(),
            name: "Samsung Generic (Download)".to_string(),
            chipset: "SAMSUNG_EXYNOS".to_string(),
            operations: vec!["read-info".to_string()],
        });
    }

    pub fn get_brands(&self) -> Vec<String> {
        let mut brands: Vec<String> = self.models.iter().map(|m| m.brand.clone()).collect();
        brands.sort();
        brands.dedup();
        brands
    }

    pub fn get_models_by_brand(&self, brand: &str) -> Vec<ModelInfo> {
        self.models.iter().filter(|m| m.brand == brand).cloned().collect()
    }

    pub fn find_model(&self, brand: &str, name: &str) -> Option<&ModelInfo> {
        self.models.iter().find(|m| m.brand == brand && m.name == name)
    }

    pub fn overwrite_models(&mut self, new_models: Vec<ModelInfo>) {
        self.models = new_models;
    }
}
