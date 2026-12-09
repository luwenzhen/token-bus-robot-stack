use aes_gcm::{Aes256Gcm, Key, Nonce};
use aes_gcm::aead::{Aead, KeyInit, OsRng};
use rand::RngCore;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("encrypt failed")]
    EncryptFail,
    #[error("decrypt failed, tampered or wrong key")]
    DecryptFail,
}

pub struct SecureStore {
    key: Key<Aes256Gcm>,
}

impl SecureStore {
    pub fn new(key_bytes: &[u8;32]) -> Self {
        Self {
            key: Key::from_slice(key_bytes)
        }
    }

    pub fn encrypt(&self, plain: &[u8]) -> Result<Vec<u8>, StorageError> {
        let cipher = Aes256Gcm::new(&self.key);
        let mut nonce_buf = [0u8;12];
        OsRng.fill_bytes(&mut nonce_buf);
        let nonce = Nonce::from_slice(&nonce_buf);
        let ciphertext = cipher.encrypt(nonce, plain).map_err(|_| StorageError::EncryptFail)?;
        let mut out = Vec::with_capacity(12 + ciphertext.len());
        out.extend_from_slice(&nonce_buf);
        out.extend_from_slice(&ciphertext);
        Ok(out)
    }

    pub fn decrypt(&self, data: &[u8]) -> Result<Vec<u8>, StorageError> {
        if data.len() < 12 {
            return Err(StorageError::DecryptFail);
        }
        let cipher = Aes256Gcm::new(&self.key);
        let nonce = Nonce::from_slice(&data[0..12]);
        cipher.decrypt(nonce, &data[12..]).map_err(|_| StorageError::DecryptFail)
    }
}
