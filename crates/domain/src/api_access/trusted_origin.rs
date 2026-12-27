//! [`TrustedOrigin`].

use thiserror::Error;

/// Origin that is not `null` nor `http(s)://host[:port]`.
#[derive(Debug, Clone, Error, PartialEq, Eq)]
#[error("api_access.invalid_trusted_origin: {0}")]
pub struct InvalidTrustedOrigin(pub String);

/// Browser origin allowed to call the API, in the form browsers send it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrustedOrigin(String);

impl TrustedOrigin {
    /// Parses `http(s)://host[:port]`, or `null` for the packaged app loaded from a file.
    pub fn parse(raw: &str) -> Result<Self, InvalidTrustedOrigin> {
        let origin = raw.trim().to_ascii_lowercase();
        if origin == "null" {
            return Ok(Self(origin));
        }
        let authority = origin.strip_prefix("http://").or_else(|| origin.strip_prefix("https://"));
        let valid = authority.is_some_and(|authority| {
            !authority.is_empty()
                && authority
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-:[]".contains(&byte))
        });
        if valid { Ok(Self(origin)) } else { Err(InvalidTrustedOrigin(raw.to_owned())) }
    }

    /// Origin as sent by browsers.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether an `Origin` header names this origin.
    pub fn matches(&self, origin: &str) -> bool {
        self.0.eq_ignore_ascii_case(origin)
    }
}

#[cfg(test)]
mod tests {
    use super::TrustedOrigin;

    #[test]
    fn accepts_browser_origins_and_null() {
        for raw in ["http://127.0.0.1:5173", "https://studio.example", "null", "http://[::1]:80"] {
            assert!(TrustedOrigin::parse(raw).is_ok(), "{raw}");
        }
    }

    #[test]
    fn rejects_wildcards_paths_and_other_schemes() {
        for raw in ["*", "", "http://", "http://*", "http://host/path", "file://host", "host:80"] {
            assert!(TrustedOrigin::parse(raw).is_err(), "{raw}");
        }
    }
}
