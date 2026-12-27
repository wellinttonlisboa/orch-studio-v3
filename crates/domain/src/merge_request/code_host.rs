//! [`CodeHost`].

use std::fmt;

use crate::vault::{SecretKey, SecretRef, SecretScope};

/// A GitLab server, as `https://gitlab.example.com`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CodeHost {
    name: String,
    encrypted: bool,
    key: SecretKey,
}

impl CodeHost {
    /// Reads a name with an optional port. None for what is not the name of a host.
    pub(super) fn new(name: &str, encrypted: bool) -> Option<Self> {
        let name = name.to_ascii_lowercase();
        let (own, port) = name.split_once(':').unwrap_or((&name, "443"));
        let good = own.starts_with(|c: char| c.is_ascii_alphanumeric())
            && own.chars().all(|c| c.is_ascii_alphanumeric() || "-.".contains(c))
            && port.parse::<u16>().is_ok();
        let scheme = if encrypted { "https" } else { "http" };
        let key = SecretKey::for_address("GITLAB_", &format!("{scheme}://{name}")).ok()?;
        good.then_some(Self { name, encrypted, key })
    }

    /// Its name, as people say it.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether what is sent there is encrypted.
    #[must_use]
    pub const fn is_encrypted(&self) -> bool {
        self.encrypted
    }

    /// Where the vault keeps the key of the person for this server, and only for it.
    #[must_use]
    pub fn key_place(&self) -> SecretRef {
        SecretRef::new(SecretScope::Global, self.key.clone())
    }
}

impl fmt::Display for CodeHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}://{}", if self.encrypted { "https" } else { "http" }, self.name)
    }
}
