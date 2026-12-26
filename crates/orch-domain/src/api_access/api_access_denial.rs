//! [`ApiAccessDenial`].

use thiserror::Error;

/// Why a request was refused. Each reason carries a stable code; wording belongs to the UI catalogs.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
#[error("{}", self.code())]
pub enum ApiAccessDenial {
    /// The `Host` does not name this machine (DNS rebinding).
    UntrustedHost,
    /// A browser page from an origin outside the trusted list sent the request.
    UntrustedOrigin,
    /// No bearer token was presented.
    MissingCredential,
    /// The bearer token matches neither the session nor a paired device.
    InvalidCredential,
}

impl ApiAccessDenial {
    /// Stable, translatable code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::UntrustedHost => "api_access.untrusted_host",
            Self::UntrustedOrigin => "api_access.untrusted_origin",
            Self::MissingCredential => "api_access.missing_credential",
            Self::InvalidCredential => "api_access.invalid_credential",
        }
    }
}
