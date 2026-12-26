//! [`AuthorizeApiRequestFailure`].

use orch_domain::ApiAccessDenial;
use thiserror::Error;

use crate::shared::ports::PortError;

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
