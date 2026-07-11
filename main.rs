//! secure_snippet — reference module for four common security-sensitive tasks.
//!
//! Each module below is written to fail closed, not open: on ambiguous input,
//! parse error, or crypto failure, the code returns an error/None rather than
//! guessing or falling back to something weaker.
//!
//! Build:   cargo build --release
//! Run:     cargo run --release

mod auth;
mod validate;
mod crypto;
mod secrets;

fn main() {
    // ---- 1. Password hashing & verification (Argon2id) ----
    let password = "correct horse battery staple";
    let hash = auth::hash_password(password).expect("hashing failed");
    println!("[auth] hash: {hash}");
    assert!(auth::verify_password(password, &hash).unwrap());
    assert!(!auth::verify_password("wrong password", &hash).unwrap());
    println!("[auth] verify OK (correct=true, wrong=false)");

    // ---- 2. Input validation (allow-list, bounded) ----
    match validate::validate_username("owl_dev-01") {
        Ok(u) => println!("[validate] accepted username: {u}"),
        Err(e) => println!("[validate] rejected: {e:?}"),
    }
    match validate::validate_username("<script>alert(1)</script>") {
        Ok(u) => println!("[validate] accepted username: {u}"),
        Err(e) => println!("[validate] rejected malicious input: {e:?}"),
    }

    // ---- 3. Authenticated encryption (AES-256-GCM) ----
    let key = crypto::generate_key();
    let plaintext = b"beast test payload";
    let ciphertext = crypto::encrypt(&key, plaintext).expect("encryption failed");
    println!("[crypto] ciphertext ({} bytes, includes nonce): {}", ciphertext.len(), hex::encode(&ciphertext));
    let decrypted = crypto::decrypt(&key, &ciphertext).expect("decryption/auth failed");
    assert_eq!(decrypted, plaintext);
    println!("[crypto] round-trip OK");

    // Tamper check: flipping a single ciphertext byte must make decryption fail.
    let mut tampered = ciphertext.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0x01;
    assert!(crypto::decrypt(&key, &tampered).is_none());
    println!("[crypto] tamper detection OK (modified ciphertext rejected)");

    // ---- 4. Secret / API key handling ----
    std::env::set_var("DEMO_API_KEY", "sk_live_demo_key_do_not_reuse");
    let api_key = secrets::ApiKey::from_env("DEMO_API_KEY").expect("env var not set");
    println!("[secrets] verify(correct)={}", api_key.verify("sk_live_demo_key_do_not_reuse"));
    println!("[secrets] verify(wrong)={}", api_key.verify("guessed_key"));
    // `api_key` is zeroized automatically when it goes out of scope (see Drop impl).
}

// Minimal hex encoder so the demo has no extra dependency just for printing.
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
}
