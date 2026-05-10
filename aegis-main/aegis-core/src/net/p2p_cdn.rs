use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone, uniffi::Record)]
pub struct P2pConfig {
    pub is_on_wifi: bool,
    pub battery_saver: bool,
    pub allowed_contacts: Vec<String>,
}

#[uniffi::export]
pub fn can_serve_p2p(
    requesting_peer_id: String,
    config: P2pConfig
) -> bool {
    // 1. Privacy Guard: Only serve to mutual contacts
    if !config.allowed_contacts.contains(&requesting_peer_id) {
        return false;
    }

    // 2. Data Guard: Disable relaying on Mobile Data (India-first optimization)
    if !config.is_on_wifi {
        return false;
    }

    // 3. Power Guard: Don't drain battery for others
    if config.battery_saver {
        return false;
    }

    true
}

#[uniffi::export]
pub fn get_p2p_hash(media_url: String) -> String {
    // Generate a unique content hash for P2P discovery
    // In a real app, this would be a Blake3 or SHA256 hash.
    format!("aegis_p2p_{}", uuid::Uuid::new_v4().to_string())
}
