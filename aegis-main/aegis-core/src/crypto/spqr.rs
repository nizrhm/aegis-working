use pqcrypto_kyber::kyber1024::{PublicKey as KyberPk, SecretKey as KyberSk, Ciphertext as KyberCt, keypair, encapsulate, decapsulate};
use pqcrypto_traits::kem::{PublicKey, SecretKey, Ciphertext, SharedSecret};
use aes_gcm::{Aes256Gcm, Key, Nonce, KeyInit};
use aes_gcm::aead::Aead;
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct PqKeyPair {
    pub public_key: Vec<u8>,
    secret_key: Vec<u8>,
}

pub fn generate_pq_keys() -> (Vec<u8>, Vec<u8>) {
    let (pk, sk) = keypair();
    (pk.as_bytes().to_vec(), sk.as_bytes().to_vec())
}

pub fn encapsulate_pq(pk_bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let pk = KyberPk::from_bytes(pk_bytes).expect("Invalid Public Key");
    let (ss, ct) = encapsulate(&pk);
    (ss.as_bytes().to_vec(), ct.as_bytes().to_vec())
}

pub fn decapsulate_pq(ct_bytes: &[u8], sk_bytes: &[u8]) -> Vec<u8> {
    let ct = KyberCt::from_bytes(ct_bytes).expect("Invalid Ciphertext");
    let sk = KyberSk::from_bytes(sk_bytes).expect("Invalid Secret Key");
    let ss = decapsulate(&ct, &sk);
    ss.as_bytes().to_vec()
}

pub struct SpqrRatchet {
    key: [u8; 32],
    counter: u32,
    last_pq_update: u32,
    update_threshold: u32,
}

impl SpqrRatchet {
    pub fn new(shared_secret: [u8; 32], update_threshold: u32) -> Self {
        Self {
            key: shared_secret,
            counter: 0,
            last_pq_update: 0,
            update_threshold,
        }
    }

    pub fn encrypt(&mut self, plaintext: &[u8]) -> (Vec<u8>, bool) {
        let key = Key::<Aes256Gcm>::from_slice(&self.key);
        let cipher = Aes256Gcm::new(key);
        let binding = self.generate_nonce();
        let nonce = Nonce::from_slice(&binding);
        
        let ciphertext = cipher.encrypt(nonce, plaintext).expect("Encryption failed");
        self.counter += 1;
        
        // Check if we need a PQ update
        let needs_update = self.counter - self.last_pq_update >= self.update_threshold;
        
        // Combine nonce and ciphertext
        let mut result = self.generate_nonce().to_vec();
        result.extend(ciphertext);
        (result, needs_update)
    }

    pub fn mark_updated(&mut self, new_secret: [u8; 32]) {
        self.key = new_secret;
        self.last_pq_update = self.counter;
    }

    fn generate_nonce(&self) -> [u8; 12] {
        let mut nonce = [0u8; 12];
        nonce[0..4].copy_from_slice(&self.counter.to_be_bytes());
        nonce
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pq_handshake() {
        let (pk, sk) = generate_pq_keys();
        let (ss_bob, ct) = encapsulate_pq(&pk);
        let ss_alice = decapsulate_pq(&ct, &sk);
        assert_eq!(ss_bob, ss_alice);
    }

    #[test]
    fn test_ratchet_encryption() {
        let shared_secret = [0u8; 32];
        let mut ratchet = SpqrRatchet::new(shared_secret, 10);
        let message = b"Hello, Aegis!";
        let (ciphertext, needs_update) = ratchet.encrypt(message);
        
        assert!(!needs_update);
        assert!(ciphertext.len() > message.len());
    }
}
