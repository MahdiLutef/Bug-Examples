//! Authenticated encryption using AES-256-GCM.
//!
//! Why GCM and not plain AES-CBC: GCM is an AEAD (authenticated encryption
//! with associated data) mode — it gives you confidentiality *and*
//! integrity/authenticity in one primitive. Plain CBC only gives
//! confidentiality, and rolling your own MAC on top is exactly how padding-
//! oracle and bit-flipping attacks happen in practice. With GCM, any
//! tampering with the ciphertext causes decryption to fail outright.
//!
//! The nonce (12 bytes for GCM) must never be reused with the same key —
//! we generate it fresh from an OS CSPRNG for every encryption and store it
//! alongside the ciphertext, since the nonce isn't secret, only unique.

use aes_gcm::aead::{Aead, OsRng};
use aes_gcm::{Aes256Gcm, KeyInit, Nonce};
use rand::RngCore;

pub type Key = [u8; 32];

/// Generate a fresh random 256-bit key from the OS CSPRNG.
/// In a real system this key itself would come from a KMS / secret store,
/// not be generated ad hoc per process — this is here for the demo only.
pub fn generate_key() -> Key {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    key
}

/// Encrypt `plaintext` under `key`. Output layout: [12-byte nonce][ciphertext+tag].
/// Prepending the nonce is safe because a nonce is public information; only
/// the key must stay secret.
pub fn encrypt(key: &Key, plaintext: &[u8]) -> Option<Vec<u8>> {
    let cipher = Aes256Gcm::new(key.into());
    let mut nonce_bytes = [0u8; 12];
    OsRng.fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher.encrypt(nonce, plaintext).ok()?;
    let mut out = Vec::with_capacity(12 + ciphertext.len());
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Some(out)
}

/// Decrypt data produced by `encrypt`. Returns None on any failure —
/// wrong key, corrupted ciphertext, or tampered bytes all fail the same
/// way, so callers can't distinguish "wrong key" from "tampered" (which
/// matters, since that distinction can itself leak information).
pub fn decrypt(key: &Key, data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 {
        return None;
    }
    let (nonce_bytes, ciphertext) = data.split_at(12);
    let cipher = Aes256Gcm::new(key.into());
    let nonce = Nonce::from_slice(nonce_bytes);
    cipher.decrypt(nonce, ciphertext).ok()
}
