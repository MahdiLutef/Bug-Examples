//! Input validation using strict allow-lists rather than deny-lists.
//!
//! Deny-lists ("reject if it contains <script>") are a losing game — there
//! is always another encoding you forgot to block. Allow-lists ("accept
//! only if every character matches a known-safe pattern") default to
//! rejecting anything unexpected, including payloads you never anticipated.
//!
//! We also bound the input length *before* running the regex, so a
//! pathological huge input can't be used to waste CPU on pattern matching
//! (defense against algorithmic-complexity / ReDoS-style abuse).

use once_cell::sync::Lazy;
use regex::Regex;

const MAX_USERNAME_LEN: usize = 32;

// Allow-list: letters, digits, underscore, dot, hyphen. 3-32 chars total.
static USERNAME_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"^[A-Za-z0-9_.-]{3,32}$").expect("static regex is valid"));

#[derive(Debug, PartialEq, Eq)]
pub enum ValidationError {
    TooLong,
    InvalidFormat,
}

/// Validate a username-style field. Returns the original &str unchanged on
/// success (no silent rewriting/escaping — we accept-or-reject, we don't
/// try to "fix" bad input, since that's how sanitization bypasses happen).
pub fn validate_username(input: &str) -> Result<&str, ValidationError> {
    if input.len() > MAX_USERNAME_LEN {
        return Err(ValidationError::TooLong);
    }
    if !USERNAME_RE.is_match(input) {
        return Err(ValidationError::InvalidFormat);
    }
    Ok(input)
}
