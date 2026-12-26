//! [`AuthorizeApiRequestHandler`].

use crate::devices::ports::BearerTokenHasher;
use crate::devices::use_cases::{VerifyDeviceTokenHandler, VerifyDeviceTokenQuery};
use crate::shared::ports::PortError;
use orch_domain::{ApiAccessDenial, ApiAccessPolicy, RequestSource};
use thiserror::Error;

/// Facts about one incoming request.
#[derive(Debug, Clone)]
pub struct AuthorizeApiRequestQuery {
    /// Where the request comes from.
    pub source: RequestSource,
    /// Raw bearer token, when one was sent.
    pub bearer_token: Option<String>,
    /// False only for the routes a client needs before it holds a token.
    pub credential_required: bool,
}

/// Why the caller was not let in.
#[derive(Debug, Error)]
pub enum AuthorizeApiRequestFailure {
    /// The request broke an access rule.
    #[error(transparent)]
    Denied(#[from] ApiAccessDenial),
    /// Paired devices could not be read, so access stays closed.
    #[error(transparent)]
    Port(#[from] PortError),
}

/// Lets in the client that owns the session token or a paired device.
pub struct AuthorizeApiRequestHandler<'a> {
    policy: &'a ApiAccessPolicy,
    session_token_hash_hex: &'a str,
    hasher: &'a dyn BearerTokenHasher,
    paired_devices: VerifyDeviceTokenHandler<'a>,
}

impl<'a> AuthorizeApiRequestHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        policy: &'a ApiAccessPolicy,
        session_token_hash_hex: &'a str,
        hasher: &'a dyn BearerTokenHasher,
        paired_devices: VerifyDeviceTokenHandler<'a>,
    ) -> Self {
        Self { policy, session_token_hash_hex, hasher, paired_devices }
    }

    /// Succeeds only when both the source and the credential are accepted.
    pub async fn handle(
        &self,
        query: AuthorizeApiRequestQuery,
    ) -> Result<(), AuthorizeApiRequestFailure> {
        self.policy.check_source(&query.source)?;
        if !query.credential_required {
            return Ok(());
        }
        let Some(token) = query.bearer_token else {
            return Err(ApiAccessDenial::MissingCredential.into());
        };
        if self.hasher.verify(&token, self.session_token_hash_hex) {
            return Ok(());
        }
        match self.paired_devices.handle(VerifyDeviceTokenQuery { bearer_token: token }).await {
            Ok(_) => Ok(()),
            Err(PortError::Unauthorized(_)) => Err(ApiAccessDenial::InvalidCredential.into()),
            Err(error) => Err(error.into()),
        }
    }
}

#[cfg(test)]
#[path = "authorize_api_request_test.rs"]
mod handler_test;
