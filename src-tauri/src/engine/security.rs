// Axiom Flasher Tools - Security & Licensing Module
// Handles HWID generation and local cryptographic license validation

use sha2::{Sha256, Digest};
use machine_uid;
use crate::engine::comm::{CommunicationError, Result};

use ed25519_dalek::{Verifier, Signature, VerifyingKey};
use aes::Aes256;
use cbc::{Encryptor, Decryptor};
use aes::cipher::{KeyIvInit, BlockEncryptMut, BlockDecryptMut};
use std::fs;
use std::path::PathBuf;
use serde_json;

pub struct SecurityManager;

/// The AXIOM public key used to verify licenses (Ed25519)
const AXIOM_PUBLIC_KEY: [u8; 32] = [
    59, 106, 39, 188, 206, 182, 164, 45, 98, 163, 168, 208, 42, 111, 13, 115, 
    101, 50, 21, 119, 29, 226, 67, 166, 58, 192, 72, 161, 139, 89, 218, 41
];

impl SecurityManager {
    /// Generates a unique Hardware ID (HWID) bound to the machine.
    /// Uses SHA-256 with a unique local salt.
    pub fn generate_hwid() -> Result<String> {
        match machine_uid::get() {
            Ok(uid) => {
                let mut hasher = Sha256::new();
                hasher.update(uid.as_bytes());
                // Add a local salt to prevent generic UID reverse lookup
                hasher.update(b"AXIOM_STUDIO_SALT_2026"); 
                Ok(hex::encode(hasher.finalize()))
            }
            Err(e) => Err(CommunicationError::Security(format!("HWID Generation Failed: {}", e))),
        }
    }

    /// Validates a license key against the current HWID using Ed25519
    /// Format: Base64(Signature[64] + HWID)
    pub fn validate_license(license_hex: &str) -> Result<bool> {
        let hwid = Self::generate_hwid()?;
        
        // Decode the license
        let decoded = match hex::decode(license_hex) {
            Ok(d) => d,
            Err(_) => return Ok(false),
        };

        if decoded.len() <= 64 {
            return Ok(false);
        }

        let (sig_bytes, msg_bytes) = decoded.split_at(64);
        let msg_str = String::from_utf8_lossy(msg_bytes);

        // Verify the message matches our HWID
        if msg_str != hwid {
            return Ok(false);
        }

        // Verify Signature
        let public_key = VerifyingKey::from_bytes(&AXIOM_PUBLIC_KEY)
            .map_err(|e| CommunicationError::Security(format!("Invalid Public Key: {}", e)))?;
        
        let signature = Signature::from_slice(sig_bytes)
            .map_err(|e| CommunicationError::Security(format!("Invalid Signature Format: {}", e)))?;

        match public_key.verify(msg_bytes, &signature) {
            Ok(_) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Returns a demo license key for the current machine (for testing)
    pub fn generate_demo_key() -> Result<String> {
        use ed25519_dalek::{SigningKey, Signer};
        
        let hwid = Self::generate_hwid()?;
        
        // Private Key for demo generation (In reality, server-side only)
        let seed = [0u8; 32];
        let signing_key = SigningKey::from_bytes(&seed);
        let signature = signing_key.sign(hwid.as_bytes());
        
        let mut result = signature.to_bytes().to_vec();
        result.extend_from_slice(hwid.as_bytes());
        
        Ok(hex::encode(result))
    }

    /// Admin Generator function for creating valid licenses directly from the app
    pub fn generate_admin_license() -> Result<String> {
        use ed25519_dalek::{SigningKey, Signer};
        use std::time::{SystemTime, UNIX_EPOCH};
        
        let start = SystemTime::now();
        let since_the_epoch = start.duration_since(UNIX_EPOCH).expect("Time went backwards");
        let millis = since_the_epoch.as_millis() as u64;
        
        // Generate pseudo-random hex parts using time and a bit of math
        let part1 = ((millis >> 16) ^ 0xABCD) & 0xFFFF;
        let part2 = ((millis >> 8) ^ 0x1234) & 0xFFFF;
        let part3 = (millis ^ 0x6789) & 0xFFFF;
        
        // Match the python script logic: AXIOM-XXXX-XXXX-XXXX
        let raw_id = format!("{:04X}{:04X}{:04X}", part1, part2, part3);
        let formatted_id = format!("AXIOM-{}-{}-{}", &raw_id[0..4], &raw_id[4..8], &raw_id[8..12]);
        
        // Use a generic static seed for the "Master Key" demo
        let seed = [1u8; 32];
        let signing_key = SigningKey::from_bytes(&seed);
        let signature = signing_key.sign(formatted_id.as_bytes());
        
        // Generating base64 of the token
        let mut result = signature.to_bytes().to_vec();
        result.extend_from_slice(formatted_id.as_bytes());
        
        use base64::{Engine as _, engine::general_purpose};
        let b64_sig = general_purpose::URL_SAFE_NO_PAD.encode(signature.to_bytes());
        
        Ok(format!("{}.{}", formatted_id, b64_sig))
    }


    /// Encrypts data using AES-256-CBC with a key derived from HWID
    #[allow(dead_code)]
    pub fn encrypt_settings(data: &[u8]) -> Result<Vec<u8>> {
        let hwid = Self::generate_hwid()?;
        let mut hasher = Sha256::new();
        hasher.update(hwid.as_bytes());
        hasher.update(b"SETTINGS_KEY_SALT");
        let key = hasher.finalize();
        
        let iv = [0u8; 16]; // In real prod, use a random IV and prepending it
        
        type Aes256CbcEnc = Encryptor<Aes256>;
        
        let mut buf = data.to_vec();
        let pos = buf.len();
        let block_size = 16;
        let padding_len = block_size - (pos % block_size);
        buf.extend(std::iter::repeat(padding_len as u8).take(padding_len));
        
        let mut cipher = Aes256CbcEnc::new(key.as_slice().into(), &iv.into());
        cipher.encrypt_blocks_mut(unsafe {
            std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut aes::cipher::Block<Aes256>, buf.len() / 16)
        });
        
        Ok(buf)
    }

    /// Decrypts data using AES-256-CBC with a key derived from HWID
    pub fn decrypt_settings(encrypted_data: &[u8]) -> Result<Vec<u8>> {
        let hwid = Self::generate_hwid()?;
        let mut hasher = Sha256::new();
        hasher.update(hwid.as_bytes());
        hasher.update(b"SETTINGS_KEY_SALT");
        let key = hasher.finalize();
        
        let iv = [0u8; 16];
        
        type Aes256CbcDec = Decryptor<Aes256>;
        
        let mut buf = encrypted_data.to_vec();
        if buf.len() % 16 != 0 {
            return Err(CommunicationError::Security("Invalid encrypted data length".into()));
        }
        
        let mut cipher = Aes256CbcDec::new(key.as_slice().into(), &iv.into());
        cipher.decrypt_blocks_mut(unsafe {
            std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut aes::cipher::Block<Aes256>, buf.len() / 16)
        });
        
        // Remove PKCS7 padding
        if let Some(&pad_len) = buf.last() {
            let pad_len = pad_len as usize;
            if pad_len > 0 && pad_len <= 16 {
                buf.truncate(buf.len() - pad_len);
            }
        }
        
        Ok(buf)
    }

    /// High-level management for encrypted application settings
    #[allow(dead_code)]
    pub fn save_settings(settings: &serde_json::Value) -> Result<()> {
        let json_str = serde_json::to_string(settings)
            .map_err(|e| CommunicationError::Security(format!("Serialization failed: {}", e)))?;
        
        let encrypted = Self::encrypt_settings(json_str.as_bytes())?;
        
        let path = PathBuf::from("AxiomSettings.dat");
        // In a real app, use app_data_dir from Tauri
        
        fs::write(path, encrypted)
            .map_err(|e| CommunicationError::FileSystem(format!("Failed to save settings: {}", e)))?;
            
        Ok(())
    }

    pub fn load_settings() -> Result<serde_json::Value> {
        let path = PathBuf::from("AxiomSettings.dat");
        if !path.exists() {
            return Ok(serde_json::json!({}));
        }
        
        let encrypted = fs::read(path)
            .map_err(|e| CommunicationError::FileSystem(format!("Failed to read settings: {}", e)))?;
            
        let decrypted = Self::decrypt_settings(&encrypted)?;
        
        let settings: serde_json::Value = serde_json::from_slice(&decrypted)
            .map_err(|e| CommunicationError::Security(format!("Deserialization failed: {}", e)))?;
            
        Ok(settings)
    }
}

/// Trait for securely overwriting sensitive data in memory
pub trait SecureWipe {
    fn wipe(&mut self);
}

impl SecureWipe for Vec<u8> {
    fn wipe(&mut self) {
        for byte in self.iter_mut() {
            unsafe { std::ptr::write_volatile(byte, 0) };
        }
        self.clear();
    }
}

impl SecureWipe for Vec<u32> {
    fn wipe(&mut self) {
        for val in self.iter_mut() {
            unsafe { std::ptr::write_volatile(val, 0) };
        }
        self.clear();
    }
}

impl SecureWipe for String {
    fn wipe(&mut self) {
        let bytes = unsafe { self.as_bytes_mut() };
        for byte in bytes.iter_mut() {
            unsafe { std::ptr::write_volatile(byte, 0) };
        }
        self.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hwid_consistency() {
        let id1 = SecurityManager::generate_hwid().unwrap();
        let id2 = SecurityManager::generate_hwid().unwrap();
        assert_eq!(id1, id2);
    }

    #[test]
    fn test_ed25519_license_validation() {
        let demo_key = SecurityManager::generate_demo_key().unwrap();
        assert!(SecurityManager::validate_license(&demo_key).unwrap());
    }

    #[test]
    fn test_invalid_license() {
        assert!(!SecurityManager::validate_license("INVALIDHEX").unwrap());
    }

    #[test]
    fn test_encryption_decryption() {
        let original = b"Sensitive Application Settings JSON";
        let encrypted = SecurityManager::encrypt_settings(original).unwrap();
        let decrypted = SecurityManager::decrypt_settings(&encrypted).unwrap();
        assert_eq!(original.to_vec(), decrypted);
    }

    #[test]
    fn test_secure_wipe_vec() {
        let mut secret = vec![1u8, 2, 3, 4, 5];
        secret.wipe();
        assert!(secret.is_empty());
        // Volatile write is hard to assert without debugger, but we check clarity
    }

    #[test]
    fn test_secure_wipe_string() {
        let mut secret = String::from("SecretKey123");
        secret.wipe();
        assert!(secret.is_empty());
    }
}
