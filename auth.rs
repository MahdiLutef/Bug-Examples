//! Password hashing and verification using Argon2id.
//!
//! Why Argon2id: it is memory-hard (expensive to parallelize on GPU/ASIC),
//! and the "id" variant mixes the data-dependent and data-independent modes,
//! giving resistance to both side-channel and GPU-cracking attacks. It is
//! the current OWASP-recommended default for password storage.
//!
//! We never store or compare plaintext passwords, never invent our own
//! hashing scheme, and never use a fast general-purpose hash (SHA-256, MD5)
//! for passwords — those are designed to be fast, which is the opposite of
//! what you want for something an attacker will try to brute-force offline.

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;

/// Hash a plaintext password with a fresh random salt.
/// Returns a self-describing string (algorithm + params + salt + hash),
/// so verification later doesn't need any side channel to know how it was hashed.
pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default(); // Argon2id, vetted default parameters
    Ok(argon2.hash_password(password.as_bytes(), &salt)?.to_string())
}

/// Verify a plaintext password against a previously stored hash string.
/// Returns Ok(false) for a genuine mismatch, Err(..) only for a malformed hash.
pub fn verify_password(password: &str, stored_hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(stored_hash)?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}
