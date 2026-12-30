//! SHA-256 of executable content.

use std::fmt::Write;

use domain::ContentHash;
use sha2::{Digest, Sha256};

/// Hex digest of `text`.
#[must_use]
pub fn content_digest(text: &str) -> ContentHash {
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        let _ = write!(hex, "{byte:02x}");
    }
    ContentHash::new(hex).unwrap_or_else(|_| fallback_hash())
}

fn fallback_hash() -> ContentHash {
    ContentHash::new("0".repeat(64)).unwrap_or_else(|_| content_digest("fallback"))
}
