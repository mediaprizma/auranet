//! Cryptography module for AuraNet
//! Uses ed25519 for signatures and SHA-2/BLAKE3 for hashing

use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};
use rand::rngs::OsRng;
use sha2::{Sha256, Digest};
use blake3::Hasher;
use serde::{Deserialize, Serialize};

/// Key pair for cryptographic operations
#[derive(Clone)]
pub struct KeyPair {
    signing_key: SigningKey,
    verifying_key: VerifyingKey,
}

impl KeyPair {
    /// Generate a new random key pair
    pub fn generate() -> Self {
        let mut csprng = OsRng {};
        let signing_key = SigningKey::generate(&mut csprng);
        let verifying_key = signing_key.verifying_key();
        
        Self {
            signing_key,
            verifying_key,
        }
    }
    
    /// Create key pair from secret key bytes (32 bytes)
    pub fn from_bytes(secret_bytes: &[u8]) -> Result<Self, String> {
        if secret_bytes.len() != 32 {
            return Err("Secret key must be 32 bytes".to_string());
        }
        
        let signing_key = SigningKey::from_bytes(secret_bytes.try_into().unwrap());
        let verifying_key = signing_key.verifying_key();
        
        Ok(Self {
            signing_key,
            verifying_key,
        })
    }
    
    /// Get public key as bytes (32 bytes)
    pub fn get_public_key_bytes(&self) -> Vec<u8> {
        self.verifying_key.as_bytes().to_vec()
    }
    
    /// Get formatted address (hex string of public key)
    pub fn get_address(&self) -> String {
        hex::encode(self.verifying_key.as_bytes())
    }
    
    /// Sign data with the private key
    pub fn sign(&self, data: &[u8]) -> Vec<u8> {
        let signature = self.signing_key.sign(data);
        signature.to_bytes().to_vec()
    }
    
    /// Verify a signature
    pub fn verify(&self, data: &[u8], signature: &[u8]) -> bool {
        if signature.len() != 64 {
            return false;
        }
        
        match Signature::from_bytes(signature.try_into().unwrap()) {
            Ok(sig) => self.verifying_key.verify(data, &sig).is_ok(),
            Err(_) => false,
        }
    }
}

/// Hash utilities
pub mod hash {
    use super::*;
    
    /// SHA-256 hash
    pub fn sha256(data: &[u8]) -> Vec<u8> {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hasher.finalize().to_vec()
    }
    
    /// BLAKE3 hash (faster, suitable for mobile)
    pub fn blake3(data: &[u8]) -> Vec<u8> {
        let mut hasher = Hasher::new();
        hasher.update(data);
        hasher.finalize().as_bytes().to_vec()
    }
    
    /// Double SHA-256 (Bitcoin-style)
    pub fn double_sha256(data: &[u8]) -> Vec<u8> {
        sha256(&sha256(data))
    }
    
    /// Hash for Merkle tree nodes
    pub fn merkle_hash(left: &[u8], right: &[u8]) -> Vec<u8> {
        let mut combined = Vec::with_capacity(left.len() + right.len());
        combined.extend_from_slice(left);
        combined.extend_from_slice(right);
        sha256(&combined)
    }
}

// Hex encoding helper
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
    
    pub fn decode(hex_str: &str) -> Result<Vec<u8>, String> {
        if hex_str.len() % 2 != 0 {
            return Err("Hex string must have even length".to_string());
        }
        
        (0..hex_str.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex_str[i..i+2], 16))
            .collect::<Result<Vec<u8>, _>>()
            .map_err(|e| format!("Invalid hex: {}", e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_keypair_generation() {
        let kp = KeyPair::generate();
        assert_eq!(kp.get_public_key_bytes().len(), 32);
        assert!(!kp.get_address().is_empty());
    }
    
    #[test]
    fn test_sign_verify() {
        let kp = KeyPair::generate();
        let data = b"test message";
        let signature = kp.sign(data);
        
        assert!(kp.verify(data, &signature));
        assert!(!kp.verify(b"wrong data", &signature));
    }
    
    #[test]
    fn test_hashing() {
        let data = b"test data";
        let hash1 = hash::sha256(data);
        let hash2 = hash::blake3(data);
        
        assert_eq!(hash1.len(), 32); // SHA-256 produces 32 bytes
        assert_eq!(hash2.len(), 32); // BLAKE3 default output is 32 bytes
        assert_ne!(hash1, hash2); // Different algorithms produce different hashes
    }
}
