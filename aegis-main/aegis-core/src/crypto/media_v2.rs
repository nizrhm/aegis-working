use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rand::RngCore;

#[derive(uniffi::Record)]
pub struct EncryptedMedia {
    pub ciphertext: Vec<u8>,
    pub media_key: Vec<u8>,
    pub nonce: Vec<u8>,
}

#[uniffi::export]
pub fn encrypt_media_v2(plaintext: Vec<u8>) -> EncryptedMedia {
    let mut key_bytes = [0u8; 32];
    let mut nonce_bytes = [0u8; 12];
    
    rand::thread_rng().fill_bytes(&mut key_bytes);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    
    let key = aes_gcm::Key::<Aes256Gcm>::from_slice(&key_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let cipher = Aes256Gcm::new(key);
    
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .expect("Encryption failed");
        
    EncryptedMedia {
        ciphertext,
        media_key: key_bytes.to_vec(),
        nonce: nonce_bytes.to_vec(),
    }
}

#[uniffi::export]
pub fn decrypt_media_v2(
    ciphertext: Vec<u8>,
    media_key: Vec<u8>,
    nonce: Vec<u8>
) -> Vec<u8> {
    let key = aes_gcm::Key::<Aes256Gcm>::from_slice(&media_key);
    let nonce = Nonce::from_slice(&nonce);
    let cipher = Aes256Gcm::new(key);
    
    cipher
        .decrypt(nonce, ciphertext.as_ref())
        .expect("Decryption failed")
}
