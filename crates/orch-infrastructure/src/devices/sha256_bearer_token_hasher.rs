//! [`BearerTokenHasher`] using SHA-256 and constant-time compare.

use orch_application::devices::ports::BearerTokenHasher;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// SHA-256 hex hasher for bearer tokens.
pub struct Sha256BearerTokenHasher;

impl BearerTokenHasher for Sha256BearerTokenHasher {
    fn hash_hex(&self, token: &str) -> String {
        let digest = Sha256::digest(token.as_bytes());
        format!("{digest:x}")
    }

    fn verify(&self, token: &str, stored_hash_hex: &str) -> bool {
        let computed = self.hash_hex(token);
        computed.as_bytes().ct_eq(stored_hash_hex.as_bytes()).into()
    }
}
