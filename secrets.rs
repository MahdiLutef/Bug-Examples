//! Handling of secrets such as API keys: constant-time comparison and
//! best-effort scrubbing from memory when no longer needed.
//!
//! Two separate concerns here:
//!   1. Comparison must be constant-time. A naive `==` on strings/bytes
//!      short-circuits on the first mismatched byte, so response time
//!      leaks how many leading bytes an attacker guessed correctly —
//!      enough to brute-force a secret byte-by-byte over the network.
//!   2. Secrets shouldn't linger in memory longer than needed. `Drop`
//!      here zeroizes the backing buffer so a heap dump / core dump / swap
//!      write taken after use is less likely to contain the raw key.
//!      (This is best-effort, not a hard guarantee — the OS, compiler
//!      optimizer, and any prior copies are outside our control — but it's
//!      strictly better than leaving secrets to be garbage-collected
//!      whenever the allocator gets around to it.)

use std::env;
use subtle::ConstantTimeEq;
use zeroize::Zeroize;

pub struct ApiKey(String);

impl ApiKey {
    /// Load a key from an environment variable. Returns None if unset —
    /// callers should fail closed (refuse the request) rather than falling
    /// back to a default key.
    pub fn from_env(var: &str) -> Option<Self> {
        env::var(var).ok().map(ApiKey)
    }

    /// Constant-time comparison against a caller-supplied value.
    pub fn verify(&self, provided: &str) -> bool {
        // ct_eq requires equal-length inputs to be meaningfully constant-time;
        // a length mismatch is not treated as secret, only the byte content is.
        if self.0.len() != provided.len() {
            return false;
        }
        self.0.as_bytes().ct_eq(provided.as_bytes()).into()
    }
}

impl Drop for ApiKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
