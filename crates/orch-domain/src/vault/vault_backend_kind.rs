//! [`VaultBackendKind`] reports which secret store adapter is active.

/// Active vault storage backend (for UI badge).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VaultBackendKind {
    /// macOS Keychain / Windows Credential Manager / Linux Secret Service.
    OsKeychain,
    /// Encrypted file fallback for headless / CI / tests.
    EncryptedLocalFallback,
}

impl VaultBackendKind {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OsKeychain => "os_keychain",
            Self::EncryptedLocalFallback => "encrypted_local_fallback",
        }
    }
}
