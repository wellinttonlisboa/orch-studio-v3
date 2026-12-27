//! [`McpSignInSession`].

/// A person signed in to a remote server. Tokens are not part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInSession {
    /// Service that signed the person in.
    pub issuer: String,
    /// When, in Unix milliseconds.
    pub signed_in_at_unix_ms: i64,
    /// When the current access ends, if the service said so.
    pub expires_at_unix_ms: Option<i64>,
    /// Whether Code Studio can renew it without the person.
    pub renews: bool,
}
