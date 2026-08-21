//! AuraNet Core Library
//! 
//! Decentralized mobile blockchain network with:
//! - Proof-of-Gesture (PoG) consensus
//! - State-Only Ledger
//! - Fractal Geo-Sharding
//! - E2EE Chat

pub mod crypto;
pub mod ledger;
pub mod pog;
pub mod network;
pub mod chat;

// Re-export main types
pub use crypto::KeyPair;
pub use ledger::StateOnlyLedger;
pub use pog::ProofOfGesture;
pub use chat::E2EEChat;

use serde::{Deserialize, Serialize};

/// AuraNet configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraNetConfig {
    /// Geographic shard ID for this node
    pub shard_id: u32,
    /// Maximum accounts to store locally (memory constraint)
    pub max_accounts: usize,
    /// PoG verification interval in seconds (12 times per day = 7200 seconds)
    pub pog_interval_secs: u64,
    /// Minimum confidence score for PoG acceptance
    pub min_pog_confidence: f32,
}

impl Default for AuraNetConfig {
    fn default() -> Self {
        Self {
            shard_id: 0,
            max_accounts: 10000,
            pog_interval_secs: 7200,
            min_pog_confidence: 0.85,
        }
    }
}

/// Main AuraNet node struct
pub struct AuraNetNode {
    config: AuraNetConfig,
    keypair: KeyPair,
    ledger: StateOnlyLedger,
    pog: ProofOfGesture,
    chat: E2EEChat,
}

impl AuraNetNode {
    /// Create a new AuraNet node
    pub fn new(config: AuraNetConfig, keypair: KeyPair) -> Result<Self, String> {
        let ledger = StateOnlyLedger::new(config.max_accounts)?;
        let pog = ProofOfGesture::new(config.min_pog_confidence);
        let chat = E2EEChat::new();
        
        Ok(Self {
            config,
            keypair,
            ledger,
            pog,
            chat,
        })
    }
    
    /// Get the node's public key
    pub fn get_public_key(&self) -> Vec<u8> {
        self.keypair.get_public_key_bytes()
    }
    
    /// Get formatted address (hex string)
    pub fn get_address(&self) -> String {
        self.keypair.get_address()
    }
    
    /// Get current balance
    pub fn get_balance(&self) -> u64 {
        self.ledger.get_balance(&self.keypair.get_public_key_bytes())
    }
    
    /// Verify a proof-of-gesture and reward if valid
    pub fn verify_gesture(&mut self, gesture_data: &[u8]) -> bool {
        if let Some(result) = self.pog.verify(gesture_data) {
            if result.is_valid && result.confidence_score >= self.config.min_pog_confidence {
                // Reward the user with tokens
                self.ledger.reward_account(
                    &self.keypair.get_public_key_bytes(),
                    10, // Base reward per PoG
                    result.verification_time,
                );
                return true;
            }
        }
        false
    }
    
    /// Create and sign a transaction
    pub fn create_transaction(&mut self, to: &[u8], amount: u64) -> Result<Vec<u8>, String> {
        self.ledger.create_transaction(
            &self.keypair,
            to,
            amount,
        )
    }
    
    /// Process an incoming transaction
    pub fn process_transaction(&mut self, tx_bytes: &[u8]) -> Result<bool, String> {
        self.ledger.process_transaction(tx_bytes)
    }
    
    /// Send an encrypted chat message
    pub fn send_message(&mut self, receiver_pubkey: &[u8], message: &str) -> Result<Vec<u8>, String> {
        self.chat.encrypt_and_send(&self.keypair, receiver_pubkey, message)
    }
    
    /// Receive and decrypt a chat message
    pub fn receive_message(&self, encrypted_msg: &[u8]) -> Result<String, String> {
        self.chat.decrypt_message(&self.keypair, encrypted_msg)
    }
    
    /// Get shard ID for this node
    pub fn get_shard_id(&self) -> u32 {
        self.config.shard_id
    }
}

// UniFFI export macro
uniffi::include_scaffolding!("auranet");
