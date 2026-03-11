#![allow(dead_code)]
use crate::engine::ai::indexer::FirmwareMeta;
use serde::{Deserialize, Serialize};

pub struct FirmwareMatcher;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchResult {
    pub exact_match: bool,
    pub confidence: u8,
    pub candidate: FirmwareMeta,
}

impl FirmwareMatcher {
    /// Attempts to match connected hardware info against the local firmware index
    pub fn find_best_match(
        index: &[FirmwareMeta],
        hw_code: Option<&str>,
        cpu_id: Option<&str>,
        chipset_family: &str, // e.g., "MediaTek", "Qualcomm"
    ) -> Vec<MatchResult> {
        let mut matches = Vec::new();

        for fw in index {
            // First pass filter: Chipset family must match if specified
            if let Some(ref fw_chipset) = fw.chipset {
                if !fw_chipset.to_lowercase().contains(&chipset_family.to_lowercase()) {
                    continue;
                }
            }

            let mut confidence = 0;
            let mut exact = false;
            let filename_upper = fw.filename.to_uppercase();

            // Hardware Code matching (usually very accurate)
            if let Some(code) = hw_code {
                let clean_code = code.to_uppercase().replace("0X", "");
                if filename_upper.contains(&clean_code) {
                    confidence += 50;
                    exact = true;
                }
            }

            // CPU ID matching (Qualcomm / Some MTK)
            if let Some(cid) = cpu_id {
                let clean_cid = cid.to_uppercase();
                if filename_upper.contains(&clean_cid) {
                    confidence += 40;
                }
            }

            // If we have some confidence, add it as a candidate
            if confidence > 0 {
                // Decay confidence slightly for smaller generic files that might false-positive
                if fw.size_mb < 500 {
                    confidence -= 10;
                }

                matches.push(MatchResult {
                    exact_match: exact,
                    confidence: confidence.min(100) as u8,
                    candidate: fw.clone(),
                });
            }
        }

        // Sort by confidence descending
        matches.sort_by(|a, b| b.confidence.cmp(&a.confidence));
        matches
    }

    /// Match based on user-provided brand/model strings (fallback)
    pub fn find_by_model(
        index: &[FirmwareMeta],
        brand: &str,
        model: &str,
    ) -> Vec<MatchResult> {
        let mut matches = Vec::new();
        let query_brand = brand.to_uppercase();
        let query_model = model.to_uppercase();

        for fw in index {
            let mut confidence = 0;
            let filename_upper = fw.filename.to_uppercase();

            if filename_upper.contains(&query_brand) {
                confidence += 30;
            } else if let Some(ref b) = fw.brand {
                 if b.to_uppercase() == query_brand {
                     confidence += 30;
                 }
            }

            if filename_upper.contains(&query_model) {
                confidence += 60;
            }

            if confidence >= 60 {
                matches.push(MatchResult {
                    exact_match: confidence >= 90,
                    confidence,
                    candidate: fw.clone(),
                });
            }
        }

        matches.sort_by(|a, b| b.confidence.cmp(&a.confidence));
        matches
    }
}
