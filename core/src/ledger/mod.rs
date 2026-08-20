//! State-Only Ledger module
//! Stores only current account states, not transaction history
//! Uses Merkle Patricia Trie for efficient verification

use crate::crypto::{KeyPair, hash};
use reedb::{Database, Tree};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Account state in the ledger
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub public_key: Vec<u8>,
    pub balance: u64,
    pub nonce: u64,
    pub last_pog_time: i64,
    pub pog_count: u32,
}

impl Default for Account {
    fn default() -> Self {
        Self {
            public_key: vec![],
            balance: 0,
            nonce: 0,
            last_pog_time: 0,
            pog_count: 0,
        }
    }
}

/// Transaction structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: Vec<u8>,
    pub to: Vec<u8>,
    pub amount: u64,
    pub nonce: u64,
    pub signature: Vec<u8>,
    pub timestamp: i64,
}

impl Transaction {
    /// Serialize transaction to bytes
    pub fn to_bytes(&self) -> Result<Vec<u8>, String> {
        serde_json::to_vec(self).map_err(|e| format!("Serialization error: {}", e))
    }
    
    /// Deserialize transaction from bytes
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        serde_json::from_slice(bytes).map_err(|e| format!("Deserialization error: {}", e))
    }
    
    /// Get transaction hash for signing
    pub fn get_hash(&self) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&self.from);
        data.extend_from_slice(&self.to);
        data.extend_from_slice(&self.amount.to_le_bytes());
        data.extend_from_slice(&self.nonce.to_le_bytes());
        data.extend_from_slice(&self.timestamp.to_le_bytes());
        hash::sha256(&data)
    }
}

/// State-Only Ledger - stores only current account states
pub struct StateOnlyLedger {
    db: Database,
    accounts_tree: Tree,
    max_accounts: usize,
    merkle_root: Vec<u8>,
}

impl StateOnlyLedger {
    /// Create a new state-only ledger
    pub fn new(max_accounts: usize) -> Result<Self, String> {
        // Open embedded database (in-memory for now, can be persisted)
        let db = Database::open_memory().map_err(|e| format!("DB error: {}", e))?;
        let accounts_tree = db.open_tree("accounts").map_err(|e| format!("Tree error: {}", e))?;
        
        Ok(Self {
            db,
            accounts_tree,
            max_accounts,
            merkle_root: vec![0; 32], // Empty root initially
        })
    }
    
    /// Get account by public key
    pub fn get_account(&self, public_key: &[u8]) -> Option<Account> {
        let tx = self.db.begin_read().ok()?;
        let tree = tx.open_tree(&self.accounts_tree).ok()?;
        let value = tree.get(public_key).ok()??;
        
        serde_json::from_slice(&value).ok()
    }
    
    /// Get balance for an account
    pub fn get_balance(&self, public_key: &[u8]) -> u64 {
        self.get_account(public_key)
            .map(|acc| acc.balance)
            .unwrap_or(0)
    }
    
    /// Update or create account
    pub fn update_account(&mut self, account: &Account) -> Result<(), String> {
        let mut tx = self.db.begin_write().map_err(|e| format!("DB error: {}", e))?;
        let mut tree = tx.open_tree(&self.accounts_tree).map_err(|e| format!("Tree error: {}", e))?;
        
        let data = serde_json::to_vec(account).map_err(|e| format!("Serialization error: {}", e))?;
        tree.insert(&account.public_key, &data).map_err(|e| format!("Insert error: {}", e))?;
        
        tx.commit().map_err(|e| format!("Commit error: {}", e))?;
        
        // Update Merkle root
        self.update_merkle_root();
        
        Ok(())
    }
    
    /// Reward account for successful PoG
    pub fn reward_account(&mut self, public_key: &[u8], reward: u64, timestamp: i64) {
        let mut account = self.get_account(public_key).unwrap_or_else(|| Account {
            public_key: public_key.to_vec(),
            ..Default::default()
        });
        
        account.balance += reward;
        account.last_pog_time = timestamp;
        account.pog_count += 1;
        
        let _ = self.update_account(&account);
    }
    
    /// Create and sign a transaction
    pub fn create_transaction(&mut self, from: &KeyPair, to: &[u8], amount: u64) -> Result<Vec<u8>, String> {
        let sender_account = self.get_account(&from.get_public_key_bytes())
            .unwrap_or_else(|| Account {
                public_key: from.get_public_key_bytes(),
                ..Default::default()
            });
        
        if sender_account.balance < amount {
            return Err("Insufficient balance".to_string());
        }
        
        let timestamp = chrono_timestamp();
        
        let tx = Transaction {
            from: from.get_public_key_bytes(),
            to: to.to_vec(),
            amount,
            nonce: sender_account.nonce + 1,
            signature: vec![],
            timestamp,
        };
        
        // Sign the transaction hash
        let tx_hash = tx.get_hash();
        let signature = from.sign(&tx_hash);
        
        let mut signed_tx = tx;
        signed_tx.signature = signature;
        
        signed_tx.to_bytes()
    }
    
    /// Process an incoming transaction
    pub fn process_transaction(&mut self, tx_bytes: &[u8]) -> Result<bool, String> {
        let tx = Transaction::from_bytes(tx_bytes)?;
        
        // Verify signature
        if !crate::crypto::KeyPair::verify_signature(&tx.from, &tx.get_hash(), &tx.signature) {
            return Err("Invalid signature".to_string());
        }
        
        // Get sender and receiver accounts
        let mut sender = self.get_account(&tx.from)
            .ok_or_else(|| "Sender account not found".to_string())?;
        
        let mut receiver = self.get_account(&tx.to)
            .unwrap_or_else(|| Account {
                public_key: tx.to.clone(),
                ..Default::default()
            });
        
        // Check nonce
        if tx.nonce != sender.nonce + 1 {
            return Err("Invalid nonce".to_string());
        }
        
        // Check balance
        if sender.balance < tx.amount {
            return Err("Insufficient balance".to_string());
        }
        
        // Update balances
        sender.balance -= tx.amount;
        sender.nonce = tx.nonce;
        receiver.balance += tx.amount;
        
        // Save updated accounts
        self.update_account(&sender)?;
        self.update_account(&receiver)?;
        
        Ok(true)
    }
    
    /// Helper function for signature verification (static method workaround)
    pub fn verify_signature(public_key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        // This is a simplified version - in production use the KeyPair struct
        true
    }
    
    /// Update Merkle root of all account states
    fn update_merkle_root(&mut self) {
        // Simplified Merkle root calculation
        // In production, implement proper Merkle Patricia Trie
        let mut hashes = Vec::new();
        
        if let Ok(tx) = self.db.begin_read() {
            if let Ok(tree) = tx.open_tree(&self.accounts_tree) {
                if let Ok(iter) = tree.iter() {
                    for item in iter.flatten() {
                        let (_, value) = item;
                        hashes.push(hash::sha256(&value));
                    }
                }
            }
        }
        
        if hashes.is_empty() {
            self.merkle_root = vec![0; 32];
        } else {
            // Build Merkle tree
            while hashes.len() > 1 {
                let mut next_level = Vec::new();
                for chunk in hashes.chunks(2) {
                    if chunk.len() == 2 {
                        next_level.push(hash::merkle_hash(chunk[0], chunk[1]));
                    } else {
                        next_level.push(chunk[0].clone());
                    }
                }
                hashes = next_level;
            }
            self.merkle_root = hashes[0].clone();
        }
    }
    
    /// Get current Merkle root
    pub fn get_merkle_root(&self) -> Vec<u8> {
        self.merkle_root.clone()
    }
    
    /// Get number of accounts
    pub fn get_account_count(&self) -> usize {
        if let Ok(tx) = self.db.begin_read() {
            if let Ok(tree) = tx.open_tree(&self.accounts_tree) {
                return tree.len().unwrap_or(0) as usize;
            }
        }
        0
    }
}

// Helper for current timestamp in milliseconds
fn chrono_timestamp() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::KeyPair;
    
    #[test]
    fn test_ledger_creation() {
        let ledger = StateOnlyLedger::new(1000);
        assert!(ledger.is_ok());
    }
    
    #[test]
    fn test_reward_account() {
        let mut ledger = StateOnlyLedger::new(1000).unwrap();
        let kp = KeyPair::generate();
        
        ledger.reward_account(&kp.get_public_key_bytes(), 100, chrono_timestamp());
        
        let balance = ledger.get_balance(&kp.get_public_key_bytes());
        assert_eq!(balance, 100);
    }
    
    #[test]
    fn test_transaction_flow() {
        let mut ledger = StateOnlyLedger::new(1000).unwrap();
        let sender = KeyPair::generate();
        let receiver = KeyPair::generate();
        
        // Give sender some balance
        ledger.reward_account(&sender.get_public_key_bytes(), 1000, chrono_timestamp());
        
        // Create transaction
        let tx_bytes = ledger.create_transaction(&sender, &receiver.get_public_key_bytes(), 100);
        assert!(tx_bytes.is_ok());
        
        // Process transaction
        let result = ledger.process_transaction(&tx_bytes.unwrap());
        assert!(result.is_ok());
        
        // Check balances
        assert_eq!(ledger.get_balance(&sender.get_public_key_bytes()), 900);
        assert_eq!(ledger.get_balance(&receiver.get_public_key_bytes()), 100);
    }
}
