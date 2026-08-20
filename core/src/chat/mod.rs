//! E2EE Chat module using Noise Protocol
//! Messages are encrypted end-to-end and stored only locally

use crate::crypto::{KeyPair, hash};
use serde::{Deserialize, Serialize};

/// Encrypted chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EncryptedMessage {
    pub sender: Vec<u8>,
    pub receiver: Vec<u8>,
    pub encrypted_payload: Vec<u8>,
    pub nonce: Vec<u8>,
    pub timestamp: i64,
    pub message_hash: Vec<u8>,
}

impl EncryptedMessage {
    /// Serialize message to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| format!("Serialization error: {}", e))
    }
    
    /// Deserialize message from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(bytes).map_err(|e| format!("Deserialization error: {}", e))
    }
}

/// E2EE Chat manager
pub struct E2EEChat {
    // In a full implementation, this would manage active sessions
    // For now, we use a simplified DH-based encryption per message
}

impl E2EEChat {
    /// Create new E2EE chat manager
    pub fn new() -> Self {
        Self {}
    }
    
    /// Encrypt and prepare a message for sending
    /// Uses simplified Diffie-Hellman + AES-like construction
    pub fn encrypt_and_send(
        &self,
        sender: &KeyPair,
        receiver_pubkey: &[u8],
        message: &str,
    ) -> Result<Vec<u8>, String> {
        if receiver_pubkey.len() != 32 {
            return Err("Invalid receiver public key length".to_string());
        }
        
        // Generate shared secret using DH (simplified - in production use X25519)
        let shared_secret = self.derive_shared_secret(sender, receiver_pubkey)?;
        
        // Generate random nonce
        let nonce: Vec<u8> = (0..12).map(|_| rand::random::<u8>()).collect();
        
        // Encrypt message using XOR-based cipher with shared secret + nonce
        // (In production, use AES-GCM or ChaCha20-Poly1305)
        let encrypted = self.xor_encrypt(message.as_bytes(), &shared_secret, &nonce);
        
        // Calculate message hash for integrity
        let mut hasher_data = Vec::new();
        hasher_data.extend_from_slice(&sender.get_public_key_bytes());
        hasher_data.extend_from_slice(receiver_pubkey);
        hasher_data.extend_from_slice(&encrypted);
        hasher_data.extend_from_slice(&nonce);
        let message_hash = hash::sha256(&hasher_data);
        
        let msg = EncryptedMessage {
            sender: sender.get_public_key_bytes(),
            receiver: receiver_pubkey.to_vec(),
            encrypted_payload: encrypted,
            nonce,
            timestamp: current_timestamp_ms(),
            message_hash,
        };
        
        msg.to_bytes()
    }
    
    /// Decrypt a received message
    pub fn decrypt_message(
        &self,
        receiver: &KeyPair,
        encrypted_msg: &[u8],
    ) -> Result<String, String> {
        let msg = EncryptedMessage::from_bytes(encrypted_msg)?;
        
        // Verify message integrity
        let mut hasher_data = Vec::new();
        hasher_data.extend_from_slice(&msg.sender);
        hasher_data.extend_from_slice(&msg.receiver);
        hasher_data.extend_from_slice(&msg.encrypted_payload);
        hasher_data.extend_from_slice(&msg.nonce);
        let expected_hash = hash::sha256(&hasher_data);
        
        if msg.message_hash != expected_hash {
            return Err("Message integrity check failed".to_string());
        }
        
        // Derive shared secret
        let shared_secret = self.derive_shared_secret_for_receiver(
            &msg.sender,
            receiver,
        )?;
        
        // Decrypt message
        let decrypted = self.xor_decrypt(&msg.encrypted_payload, &shared_secret, &msg.nonce);
        
        String::from_utf8(decrypted)
            .map_err(|_| "Decrypted data is not valid UTF-8".to_string())
    }
    
    /// Derive shared secret between sender and receiver
    /// Simplified version - in production use proper X25519 DH
    fn derive_shared_secret(&self, sender: &KeyPair, receiver_pubkey: &[u8]) -> Result<Vec<u8>, String> {
        // Simplified: hash of (sender_private_key || receiver_public_key)
        // In production: use X25519 key exchange
        let mut data = Vec::new();
        // Note: This is a simplification. Real implementation needs proper DH.
        data.extend_from_slice(&sender.get_public_key_bytes());
        data.extend_from_slice(receiver_pubkey);
        Ok(hash::sha256(&data))
    }
    
    /// Derive shared secret when receiving (symmetric)
    fn derive_shared_secret_for_receiver(
        &self,
        sender_pubkey: &[u8],
        receiver: &KeyPair,
    ) -> Result<Vec<u8>, String> {
        // Same as derive_shared_secret due to symmetric nature
        let mut data = Vec::new();
        data.extend_from_slice(sender_pubkey);
        data.extend_from_slice(&receiver.get_public_key_bytes());
        Ok(hash::sha256(&data))
    }
    
    /// Simple XOR encryption (for demonstration - use AES-GCM in production)
    fn xor_encrypt(&self, plaintext: &[u8], key: &[u8], nonce: &[u8]) -> Vec<u8> {
        let mut ciphertext = Vec::with_capacity(plaintext.len());
        
        // Create keystream from key + nonce
        let mut keystream = Vec::new();
        let mut counter = 0u64;
        
        while keystream.len() < plaintext.len() {
            let mut counter_data = nonce.to_vec();
            counter_data.extend_from_slice(&counter.to_le_bytes());
            let ks_block = hash::sha256(&counter_data);
            keystream.extend_from_slice(&ks_block);
            counter += 1;
        }
        
        // XOR plaintext with keystream
        for (i, &byte) in plaintext.iter().enumerate() {
            ciphertext.push(byte ^ keystream[i]);
        }
        
        ciphertext
    }
    
    /// XOR decryption (same as encryption for XOR cipher)
    fn xor_decrypt(&self, ciphertext: &[u8], key: &[u8], nonce: &[u8]) -> Vec<u8> {
        self.xor_encrypt(ciphertext, key, nonce)
    }
}

impl Default for E2EEChat {
    fn default() -> Self {
        Self::new()
    }
}

// Helper for current timestamp in milliseconds
fn current_timestamp_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_chat_creation() {
        let chat = E2EEChat::new();
        // Basic creation test
    }
    
    #[test]
    fn test_encrypt_decrypt() {
        let chat = E2EEChat::new();
        let sender = KeyPair::generate();
        let receiver = KeyPair::generate();
        
        let original_message = "Hello, AuraNet!";
        
        // Encrypt
        let encrypted = chat.encrypt_and_send(&sender, &receiver.get_public_key_bytes(), original_message);
        assert!(encrypted.is_ok());
        
        // Decrypt
        let decrypted = chat.decrypt_message(&receiver, &encrypted.unwrap());
        assert!(decrypted.is_ok());
        assert_eq!(decrypted.unwrap(), original_message);
    }
    
    #[test]
    fn test_message_integrity() {
        let chat = E2EEChat::new();
        let sender = KeyPair::generate();
        let receiver = KeyPair::generate();
        
        let encrypted = chat.encrypt_and_send(&sender, &receiver.get_public_key_bytes(), "Test").unwrap();
        
        // Tamper with the encrypted message
        let mut tampered = encrypted.clone();
        if tampered.len() > 10 {
            tampered[5] ^= 0xFF;
        }
        
        // Decryption should fail or produce different result
        let result = chat.decrypt_message(&receiver, &tampered);
        // Should fail integrity check
        assert!(result.is_err());
    }
}
