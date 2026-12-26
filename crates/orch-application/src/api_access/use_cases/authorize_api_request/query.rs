//! [`AuthorizeApiRequestQuery`].

use orch_domain::RequestSource;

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
