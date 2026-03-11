// Supabase Cloud Client
// Handles real-time model and loader synchronization

use std::env;
use reqwest::Client;
use crate::engine::models::ModelInfo;
use crate::engine::loaders::LoaderInfo;

#[allow(dead_code)]
pub struct SupabaseClient {
    url: String,
    key: String,
    http: Client,
    table_models: String,
    table_loaders: String,
    bucket_loaders: String,
    pub(crate) auth_token: parking_lot::RwLock<Option<String>>,
}

impl SupabaseClient {
    pub fn new() -> Option<Self> {
        // Attempt to load from env
        let url = env::var("SUPABASE_URL").ok()?;
        let key = env::var("SUPABASE_KEY").ok()?;
        
        // Configurable names with defaults
        let table_models = env::var("SUPABASE_TABLE_MODELS").unwrap_or_else(|_| "axiom_models".to_string());
        let table_loaders = env::var("SUPABASE_TABLE_LOADERS").unwrap_or_else(|_| "axiom_loaders".to_string());
        let bucket_loaders = env::var("SUPABASE_BUCKET_LOADERS").unwrap_or_else(|_| "axiom_loaders".to_string());
        
        Some(Self {
            url,
            key,
            http: Client::new(),
            table_models,
            table_loaders,
            bucket_loaders,
            auth_token: parking_lot::RwLock::new(None),
        })
    }

    /// Fetches the model list from the "models" table
    #[allow(dead_code)]
    pub async fn fetch_models(&self) -> Result<Vec<ModelInfo>, String> {
        let endpoint = format!("{}/rest/v1/{}?select=*", self.url, self.table_models);
        
        let response = self.http.get(&endpoint)
            .header("apikey", &self.key)
            .header("Authorization", format!("Bearer {}", self.key))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("Supabase error: {}", response.status()));
        }

        response.json::<Vec<ModelInfo>>().await.map_err(|e| format!("JSON Error: {}", e))
    }

    /// Fetches the manifest for loaders
    #[allow(dead_code)]
    pub async fn fetch_loaders_manifest(&self) -> Result<Vec<LoaderInfo>, String> {
        let endpoint = format!("{}/rest/v1/{}?select=*", self.url, self.table_loaders);
        
        let response = self.http.get(&endpoint)
            .header("apikey", &self.key)
            .header("Authorization", format!("Bearer {}", self.key))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("Supabase error: {}", response.status()));
        }

        response.json::<Vec<LoaderInfo>>().await.map_err(|e| format!("JSON Error: {}", e))
    }

    /// Downloads a loader from Supabase Storage
    #[allow(dead_code)]
    pub async fn download_loader(&self, filename: &str) -> Result<Vec<u8>, String> {
        // Assumes the configured bucket exist in Supabase Storage
        let endpoint = format!("{}/storage/v1/object/public/{}/{}", self.url, self.bucket_loaders, filename);
        
        let response = self.http.get(&endpoint)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("Failed to download loader: {}", response.status()));
        }

        Ok(response.bytes().await.map_err(|e| e.to_string())?.to_vec())
    }

    /// Authenticates a user with Supabase GoTrue
    #[allow(dead_code)]
    pub async fn login(&self, email: &str, password: &str) -> Result<String, String> {
        let endpoint = format!("{}/auth/v1/token?grant_type=password", self.url);
        
        let body = serde_json::json!({
            "email": email,
            "password": password
        });

        let response = self.http.post(&endpoint)
            .header("apikey", &self.key)
            .json(&body)
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("Auth error: {}", response.status()));
        }

        let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
        if let Some(token) = data["access_token"].as_str() {
            *self.auth_token.write() = Some(token.to_string());
            Ok(token.to_string())
        } else {
            Err("Failed to parse access token from response".to_string())
        }
    }

    /// Clears the current session
    #[allow(dead_code)]
    pub fn logout(&self) {
        *self.auth_token.write() = None;
    }

    /// Fetches the authenticated user's email from the cloud
    #[allow(dead_code)]
    pub async fn get_user_email(&self) -> Result<Option<String>, String> {
        let token = {
            let guard = self.auth_token.read();
            match guard.as_ref() {
                Some(t) => t.clone(),
                None => return Ok(None),
            }
        };

        let endpoint = format!("{}/auth/v1/user", self.url);
        
        let response = self.http.get(&endpoint)
            .header("apikey", &self.key)
            .header("Authorization", format!("Bearer {}", token))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if response.status().is_success() {
            let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
            if let Some(email) = data["email"].as_str() {
                Ok(Some(email.to_string()))
            } else {
                Ok(None)
            }
        } else {
            // Token might be expired or invalid
            *self.auth_token.write() = None;
            Ok(None)
        }
    }

    /// Validates a license key against the Supabase "license_keys" table
    #[allow(dead_code)]
    pub async fn validate_cloud_license(&self, license_key: &str, hwid: &str) -> Result<bool, String> {
        // Query for a row matching license_key, hwid_hash, AND status='unused' or 'used'
        // PostgREST syntax: ?license_key=eq.KEY&hwid_hash=eq.HWID&status=in.(unused,used)
        let endpoint = format!(
            "{}/rest/v1/license_keys?license_key=eq.{}&select=status,hwid_hash",
            self.url, license_key
        );
        
        let response = self.http.get(&endpoint)
            .header("apikey", &self.key)
            .header("Authorization", format!("Bearer {}", self.key))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if !response.status().is_success() {
            return Err(format!("Supabase error: {}", response.status()));
        }

        let results: Vec<serde_json::Value> = response.json().await.map_err(|e| e.to_string())?;
        
        if let Some(res) = results.first() {
            let status = res["status"].as_str().unwrap_or("");
            let db_hwid = res["hwid_hash"].as_str().unwrap_or("");

            // If it's blocked, fail
            if status == "blocked" {
                return Ok(false);
            }

            // If it's already bound (status=used), check if HWID matches
            if status == "used" && db_hwid != hwid {
                return Ok(false);
            }

            // In a real app, we would also hit a PATCH endpoint to update status to 'used' 
            // and set the hwid_hash if it was previously 'unused'.
            Ok(true)
        } else {
            Ok(false) // No such key
        }
    }
}
