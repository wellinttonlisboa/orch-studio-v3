//! SHA-256 hashing and constant-time verification for bearer tokens.

/// Hashes and verifies device bearer tokens (no plaintext persistence).
pub trait BearerTokenHasher: Send + Sync {
    /// SHA-256 hex digest of `token`.
    fn hash_hex(&self, token: &str) -> String;

    /// Constant-time equality against a stored digest.
    fn verify(&self, token: &str, stored_hash_hex: &str) -> bool;
}
