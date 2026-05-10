use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use pbkdf2::pbkdf2_hmac;
use sha2::Sha256;
use rand::RngCore;

#[derive(uniffi::Record)]
pub struct BackupArchive {
    pub ciphertext: Vec<u8>,
    pub salt: Vec<u8>,
    pub nonce: Vec<u8>,
}

#[uniffi::export]
pub fn encrypt_backup_vault(plaintext: Vec<u8>, passphrase: String) -> BackupArchive {
    let mut salt = [0u8; 16];
    let mut nonce_bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    // Derive a strong 256-bit key using PBKDF2 (Aegis Standard: 100k iterations)
    let mut key_bytes = [0u8; 32];
    pbkdf2_hmac::<Sha256>(passphrase.as_bytes(), &salt, 100_000, &mut key_bytes);

    let key = aes_gcm::Key::<Aes256Gcm>::from_slice(&key_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let cipher = Aes256Gcm::new(key);

    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .expect("Backup encryption failed");

    BackupArchive {
        ciphertext,
        salt: salt.to_vec(),
        nonce: nonce_bytes.to_vec(),
    }
}

#[uniffi::export]
pub fn decrypt_backup_vault(
    archive: BackupArchive,
    passphrase: String
) -> Vec<u8> {
    let mut key_bytes = [0u8; 32];
    pbkdf2_hmac::<Sha256>(passphrase.as_bytes(), &archive.salt, 100_000, &mut key_bytes);

    let key = aes_gcm::Key::<Aes256Gcm>::from_slice(&key_bytes);
    let nonce = Nonce::from_slice(&archive.nonce);
    let cipher = Aes256Gcm::new(key);

    cipher
        .decrypt(nonce, archive.ciphertext.as_ref())
        .expect("Backup decryption failed")
}
