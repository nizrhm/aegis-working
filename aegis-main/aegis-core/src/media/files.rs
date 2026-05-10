use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::fs::File;

#[uniffi::export]
pub fn calculate_file_sha256(file_path: String) -> String {
    let mut file = match File::open(&file_path) {
        Ok(f) => f,
        Err(_) => return "".to_string(),
    };

    let mut hasher = Sha256::new();
    let mut buffer = [0; 65536]; // 64KB chunks to avoid high memory pressure

    loop {
        let n = match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(_) => return "".to_string(),
        };
        hasher.update(&buffer[..n]);
    }

    format!("{:x}", hasher.finalize())
}

#[uniffi::export]
pub fn validate_file_integrity(file_path: String, expected_hash: String) -> bool {
    let actual_hash = calculate_file_sha256(file_path);
    actual_hash == expected_hash
}

#[derive(uniffi::Record)]
pub struct FileMetadata {
    pub name: String,
    pub size: u64,
    pub mime_type: String,
    pub hash: String,
}
