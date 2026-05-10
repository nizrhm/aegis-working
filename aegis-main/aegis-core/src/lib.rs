pub mod crypto;
pub mod safety;
pub mod net;
pub mod media;
pub mod migration;

pub mod net_calls {
    pub use crate::net::calls::*;
}
pub mod media_files {
    pub use crate::media::files::*;
}

use crate::crypto::spqr;
use uuid::Uuid;

#[derive(uniffi::Record)]
pub struct KeyPair {
    pub public_key: Vec<u8>,
    pub secret_key: Vec<u8>,
}

#[derive(uniffi::Record)]
pub struct EncapsulatedSecret {
    pub shared_secret: Vec<u8>,
    pub ciphertext: Vec<u8>,
}

#[uniffi::export]
pub fn generate_keys() -> KeyPair {
    let (pk, sk) = spqr::generate_pq_keys();
    KeyPair { public_key: pk, secret_key: sk }
}

#[uniffi::export]
pub fn create_shared_secret(public_key: Vec<u8>) -> EncapsulatedSecret {
    let (ss, ct) = spqr::encapsulate_pq(&public_key);
    EncapsulatedSecret { shared_secret: ss, ciphertext: ct }
}

#[derive(uniffi::Enum)]
pub enum MigrationStatus {
    Scanning,
    Connecting,
    Downloading { progress: f32 },
    Decrypting,
    Complete,
    Failed { reason: String },
}

#[derive(uniffi::Record)]
pub struct MigrationProgress {
    pub status: MigrationStatus,
    pub message_count: u32,
}

#[uniffi::export]
pub fn process_qr_code(code: String) -> MigrationProgress {
    MigrationProgress {
        status: MigrationStatus::Connecting,
        message_count: 0,
    }
}

#[uniffi::export]
pub fn recover_shared_secret(ciphertext: Vec<u8>, secret_key: Vec<u8>) -> Vec<u8> {
    spqr::decapsulate_pq(&ciphertext, &secret_key)
}

// --- Revocation & Expiry ---

#[derive(uniffi::Record)]
pub struct RevokeSignal {
    pub message_id: String,
    pub sender: String,
    pub timestamp: i64,
}

#[uniffi::export]
pub fn create_revoke_signal(message_id: String, sender: String) -> String {
    let signal = RevokeSignal {
        message_id,
        sender,
        timestamp: chrono::Utc::now().timestamp_millis(),
    };
    serde_json::to_string(&signal).unwrap_or_else(|_| "{}".to_string())
}

#[uniffi::export]
pub fn should_expire_message(sent_timestamp: i64, ttl_days: i32) -> bool {
    if ttl_days <= 0 {
        return false; // "Keep Forever" default
    }
    
    let now = chrono::Utc::now().timestamp_millis();
    let ttl_millis = (ttl_days as i64) * 24 * 60 * 60 * 1000;
    
    now > (sent_timestamp + ttl_millis)
}

#[uniffi::export]
pub fn get_current_timestamp() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

uniffi::setup_scaffolding!();
