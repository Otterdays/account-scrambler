use ring::aead::{Aad, BoundKey, Nonce, NonceSequence, OpeningKey, SealingKey, UnboundKey, AES_256_GCM, NONCE_LEN};
use ring::rand::{SecureRandom, SystemRandom};
use thiserror::Error;

use super::model::EncryptedCredentials;

#[derive(Error, Debug)]
pub enum CryptoError {
    #[error("Encryption failed: {0}")]
    EncryptionFailed(String),
    #[error("Decryption failed: {0}")]
    DecryptionFailed(String),
    #[error("Key generation failed: {0}")]
    KeyGeneration(String),
}

struct CounterNonceSequence {
    nonce: [u8; NONCE_LEN],
}

impl CounterNonceSequence {
    fn new(nonce: [u8; NONCE_LEN]) -> Self {
        Self { nonce }
    }
}

impl NonceSequence for CounterNonceSequence {
    fn advance(&mut self) -> Result<Nonce, ring::error::Unspecified> {
        Nonce::try_assume_unique_for_key(&self.nonce)
    }
}

/// Generate a new random encryption key (32 bytes for AES-256-GCM)
pub fn generate_key() -> Result<Vec<u8>, CryptoError> {
    let rng = SystemRandom::new();
    let mut key = vec![0u8; 32];
    rng.fill(&mut key)
        .map_err(|_| CryptoError::KeyGeneration("Failed to generate random key".into()))?;
    Ok(key)
}

/// Encrypt data using AES-256-GCM
pub fn encrypt(plaintext: &[u8], key: &[u8]) -> Result<EncryptedCredentials, CryptoError> {
    let rng = SystemRandom::new();

    // Generate random nonce
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rng.fill(&mut nonce_bytes)
        .map_err(|_| CryptoError::EncryptionFailed("Failed to generate nonce".into()))?;

    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| CryptoError::EncryptionFailed("Invalid key".into()))?;

    let mut sealing_key = SealingKey::new(unbound_key, CounterNonceSequence::new(nonce_bytes));

    let mut in_out = plaintext.to_vec();
    sealing_key
        .seal_in_place_append_tag(Aad::empty(), &mut in_out)
        .map_err(|_| CryptoError::EncryptionFailed("Sealing failed".into()))?;

    Ok(EncryptedCredentials {
        encrypted_data: in_out,
        nonce: nonce_bytes.to_vec(),
    })
}

/// Decrypt data using AES-256-GCM
pub fn decrypt(encrypted: &EncryptedCredentials, key: &[u8]) -> Result<Vec<u8>, CryptoError> {
    let nonce_bytes: [u8; NONCE_LEN] = encrypted.nonce[..]
        .try_into()
        .map_err(|_| CryptoError::DecryptionFailed("Invalid nonce length".into()))?;

    let unbound_key = UnboundKey::new(&AES_256_GCM, key)
        .map_err(|_| CryptoError::DecryptionFailed("Invalid key".into()))?;

    let mut opening_key = OpeningKey::new(unbound_key, CounterNonceSequence::new(nonce_bytes));

    let mut in_out = encrypted.encrypted_data.clone();
    let plaintext = opening_key
        .open_in_place(Aad::empty(), &mut in_out)
        .map_err(|_| CryptoError::DecryptionFailed("Decryption failed".into()))?;

    Ok(plaintext.to_vec())
}
