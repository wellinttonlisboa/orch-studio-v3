//! [`ApiSessionToken`].

use std::fmt;

use thiserror::Error;

/// Shortest accepted token: 128 bits written as hex.
const MIN_LEN: usize = 32;

/// Rejected session token. The value itself is never echoed.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
#[error("api_access.invalid_session_token")]
pub struct InvalidApiSessionToken;

/// Secret shared between one running API and the client that started it.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiSessionToken(String);

impl ApiSessionToken {
    /// Accepts visible ASCII of at least 32 characters, so it always fits an HTTP header.
    pub fn parse(raw: &str) -> Result<Self, InvalidApiSessionToken> {
        let token = raw.trim();
        if token.len() < MIN_LEN || !token.bytes().all(|byte| byte.is_ascii_graphic()) {
            return Err(InvalidApiSessionToken);
        }
        Ok(Self(token.to_owned()))
    }

    /// Exposes the secret to hash it or hand it to the client.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiSessionToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ApiSessionToken(***)")
    }
}

#[cfg(test)]
mod tests {
    use super::{ApiSessionToken, InvalidApiSessionToken};

    #[test]
    fn trims_the_line_ending_of_a_piped_token() {
        let token = ApiSessionToken::parse(&format!("{}\n", "a".repeat(64))).expect("token");
        assert_eq!(token.expose(), "a".repeat(64));
    }

    #[test]
    fn rejects_short_or_unprintable_tokens() {
        assert_eq!(ApiSessionToken::parse(""), Err(InvalidApiSessionToken));
        assert_eq!(ApiSessionToken::parse(&"a".repeat(31)), Err(InvalidApiSessionToken));
        assert_eq!(ApiSessionToken::parse(&"a b".repeat(20)), Err(InvalidApiSessionToken));
    }

    #[test]
    fn debug_never_prints_the_secret() {
        let token = ApiSessionToken::parse(&"s3cret".repeat(8)).expect("token");
        assert!(!format!("{token:?}").contains("s3cret"));
    }
}
