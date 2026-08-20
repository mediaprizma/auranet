//! Network module for P2P communication
//! Uses libp2p for decentralized networking

use crate::proto;
use std::collections::HashMap;

/// Geographic shard information
#[derive(Debug, Clone)]
pub struct ShardInfo {
    pub shard_id: u32,
    pub lat_min: f64,
    pub lat_max: f64,
    pub lon_min: f64,
    pub lon_max: f64,
    pub peer_ids: Vec<Vec<u8>>,
}

impl ShardInfo {
    /// Check if coordinates are within this shard
    pub fn contains(&self, lat: f64, lon: f64) -> bool {
        lat >= self.lat_min && lat <= self.lat_max &&
        lon >= self.lon_min && lon <= self.lon_max
    }
    
    /// Get shard ID for given coordinates
    pub fn get_shard_for_coords(lat: f64, lon: f64) -> u32 {
        // Simple geographic sharding based on grid
        // In production, use more sophisticated fractal geo-sharding
        let lat_grid = ((lat + 90.0) / 10.0) as u32; // 18 latitude bands
        let lon_grid = ((lon + 180.0) / 20.0) as u32; // 18 longitude bands
        lat_grid * 18 + lon_grid
    }
}

/// P2P Network node
pub struct P2PNode {
    shard_info: ShardInfo,
    connected_peers: HashMap<Vec<u8>, PeerInfo>,
}

#[derive(Debug, Clone)]
struct PeerInfo {
    peer_id: Vec<u8>,
    last_seen: i64,
    is_online: bool,
}

impl P2PNode {
    /// Create new P2P node for given shard
    pub fn new(shard_id: u32, lat: f64, lon: f64) -> Self {
        let shard_info = Self::calculate_shard_info(shard_id, lat, lon);
        
        Self {
            shard_info,
            connected_peers: HashMap::new(),
        }
    }
    
    /// Calculate shard info based on position
    fn calculate_shard_info(shard_id: u32, lat: f64, lon: f64) -> ShardInfo {
        // Each shard covers approximately 10x20 degrees
        let base_lat = (shard_id / 18) as f64 * 10.0 - 90.0;
        let base_lon = (shard_id % 18) as f64 * 20.0 - 180.0;
        
        ShardInfo {
            shard_id,
            lat_min: base_lat,
            lat_max: base_lat + 10.0,
            lon_min: base_lon,
            lon_max: base_lon + 20.0,
            peer_ids: Vec::new(),
        }
    }
    
    /// Add a peer to the network
    pub fn add_peer(&mut self, peer_id: Vec<u8>) {
        let peer_info = PeerInfo {
            peer_id: peer_id.clone(),
            last_seen: current_timestamp_ms(),
            is_online: true,
        };
        
        self.connected_peers.insert(peer_id, peer_info);
        self.shard_info.peer_ids.push(peer_id);
    }
    
    /// Remove a peer from the network
    pub fn remove_peer(&mut self, peer_id: &[u8]) {
        if let Some(peer) = self.connected_peers.get_mut(peer_id) {
            peer.is_online = false;
        }
    }
    
    /// Get number of connected peers
    pub fn peer_count(&self) -> usize {
        self.connected_peers.values()
            .filter(|p| p.is_online)
            .count()
    }
    
    /// Get shard info
    pub fn get_shard_info(&self) -> &ShardInfo {
        &self.shard_info
    }
    
    /// Broadcast message to all peers in shard
    pub fn broadcast(&self, message: &[u8]) -> Result<usize, String> {
        // In production, this would use libp2p gossipsub
        // For now, just count online peers
        Ok(self.peer_count())
    }
    
    /// Send message to specific peer
    pub fn send_to_peer(&self, peer_id: &[u8], message: &[u8]) -> Result<bool, String> {
        if !self.connected_peers.contains_key(peer_id) {
            return Err("Peer not found".to_string());
        }
        
        // In production, this would use libp2p direct message
        Ok(true)
    }
    
    /// Discover peers in geographic vicinity
    pub fn discover_nearby_peers(&self, lat: f64, lon: f64, max_peers: usize) -> Vec<Vec<u8>> {
        // In production, this would use libp2p Kademlia DHT with geographic hints
        self.connected_peers.values()
            .filter(|p| p.is_online)
            .take(max_peers)
            .map(|p| p.peer_id.clone())
            .collect()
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
    fn test_shard_creation() {
        let node = P2PNode::new(0, 55.7558, 37.6173); // Moscow coordinates
        assert_eq!(node.get_shard_info().shard_id, 0);
    }
    
    #[test]
    fn test_shard_contains() {
        let shard = ShardInfo {
            shard_id: 1,
            lat_min: 50.0,
            lat_max: 60.0,
            lon_min: 30.0,
            lon_max: 40.0,
            peer_ids: vec![],
        };
        
        assert!(shard.contains(55.0, 35.0));
        assert!(!shard.contains(45.0, 35.0));
    }
    
    #[test]
    fn test_peer_management() {
        let mut node = P2PNode::new(0, 55.0, 37.0);
        
        let peer1 = vec![1, 2, 3];
        let peer2 = vec![4, 5, 6];
        
        node.add_peer(peer1.clone());
        node.add_peer(peer2.clone());
        
        assert_eq!(node.peer_count(), 2);
        
        node.remove_peer(&peer1);
        assert_eq!(node.peer_count(), 1);
    }
    
    #[test]
    fn test_shard_for_coords() {
        let shard_id = ShardInfo::get_shard_for_coords(55.7558, 37.6173);
        assert!(shard_id > 0);
    }
}
