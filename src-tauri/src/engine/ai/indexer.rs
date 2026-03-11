use walkdir::WalkDir;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirmwareMeta {
    pub file_path: String,
    pub filename: String,
    pub ext: String,
    pub brand: Option<String>,
    pub model: Option<String>,
    pub chipset: Option<String>,
    pub version: Option<String>,
    pub size_mb: u64,
}

pub struct LocalIndexer;

impl LocalIndexer {
    /// Scans a given root directory for firmware archives
    pub fn scan_directory(root: &str) -> Vec<FirmwareMeta> {
        let mut results = Vec::new();
        let target_exts = vec!["ofp", "pac", "md5", "tar", "zip", "rar", "gz", "tgz", "xml", "txt"]; // xml/txt for scatter/rawprogram

        for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    let ext_lower = ext.to_lowercase();
                    let file_name = path.file_name().unwrap_or_default().to_string_lossy().to_string();
                    let file_name_lower = file_name.to_lowercase();
                    
                    let mut matched = target_exts.contains(&ext_lower.as_str());
                    // Special case for composite extensions
                    if file_name_lower.ends_with(".tar.md5") {
                        matched = true;
                    }

                    if matched {
                        let meta = Self::parse_metadata(path, &file_name, &ext_lower);
                        results.push(meta);
                    }
                }
            }
        }
        results
    }

    /// Basic heuristic to extract brand, model, and chipset from filename
    fn parse_metadata(path: &Path, filename: &str, ext: &str) -> FirmwareMeta {
        let file_path = path.to_string_lossy().to_string();
        let size_mb = fs::metadata(path).map(|m| m.len() / (1024 * 1024)).unwrap_or(0);
        
        let mut brand = None;
        let mut model = None;
        let mut chipset = None;
        let mut version = None;

        let filename_upper = filename.to_uppercase();

        // Heuristics for Brand & Model
        if filename_upper.contains("OPPO") || filename_upper.contains("CPH") || filename_upper.contains("RMX") || filename_upper.contains("REALME") {
            if filename_upper.contains("RMX") || filename_upper.contains("REALME") {
                brand = Some("Realme".to_string());
                if let Some(idx) = filename_upper.find("RMX") {
                    model = Some(filename_upper[idx..idx+7].to_string());
                }
            } else {
                brand = Some("Oppo".to_string());
                if let Some(idx) = filename_upper.find("CPH") {
                    model = Some(filename_upper[idx..idx+7].to_string());
                }
            }
        } else if filename_upper.contains("XIAOMI") || filename_upper.ends_with("TGZ") || filename_upper.contains("GLOBAL_IMAGES") {
            brand = Some("Xiaomi".to_string());
        } else if filename_upper.ends_with(".TAR.MD5") || filename_upper.contains("SAMSUNG") {
            brand = Some("Samsung".to_string());
            if let Some(idx) = filename_upper.find("SM-") {
                model = Some(filename_upper[idx..idx+8].to_string());
            }
        } else if filename_upper.ends_with(".PAC") || filename_upper.contains("SPD") {
             brand = Some("Spreadtrum".to_string());
        } else if filename_upper.contains("VIVO") || filename_upper.contains("PD") {
            brand = Some("Vivo".to_string());
            if let Some(idx) = filename_upper.find("PD") {
                // PD1931F_EX ...
                if idx + 6 < filename_upper.len() {
                    let end_idx = filename_upper[idx..].find('_').map(|i| idx + i).unwrap_or(filename_upper.len());
                    model = Some(filename_upper[idx..end_idx].to_string());
                }
            }
        }

        // Heuristics for Chipset
        if filename_upper.contains("MT6") || filename_upper.contains("MT8") || filename_upper.contains("MEDIATEK") || filename_upper.contains("SCATTER") {
            chipset = Some("MediaTek".to_string());
            if let Some(idx) = filename_upper.find("MT6") {
                chipset = Some(format!("MediaTek {}", &filename_upper[idx..idx+6]));
            }
        } else if filename_upper.contains("SM8") || filename_upper.contains("SDM") || filename_upper.contains("MSM") || filename_upper.contains("QUALCOMM") || filename_upper.contains("RAWPROGRAM") {
            chipset = Some("Qualcomm".to_string());
        } else if filename_upper.contains("SPD") || filename_upper.contains("SC7") || ext == "pac" {
            chipset = Some("Spreadtrum".to_string());
        } else if filename_upper.contains("EXYNOS") {
            chipset = Some("Exynos".to_string());
        }

        // Version heuristic (very naive, looks for common version tags)
        if let Some(idx) = filename_upper.find("V1") {
            version = Some(filename_upper[idx..idx+5].trim_end_matches('_').to_string());
        } else if let Some(idx) = filename_upper.find("A.") {
             version = Some(filename_upper[idx..idx+4].trim_end_matches('_').to_string());
        }

        FirmwareMeta {
            file_path,
            filename: filename.to_string(),
            ext: ext.to_string(),
            brand,
            model,
            chipset,
            version,
            size_mb,
        }
    }
}
