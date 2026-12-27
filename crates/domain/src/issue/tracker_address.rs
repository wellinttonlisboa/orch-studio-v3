//! [`TrackerAddress`].

use std::fmt;
use std::fmt::Write as _;

use super::error::IssueError;
use crate::vault::{SecretKey, SecretRef, SecretScope};

/// Where a tracker answers, as `https://redmine.example.com`, always without the last slash.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TrackerAddress {
    text: String,
    key: SecretKey,
}

impl TrackerAddress {
    /// Reads an address. One with a user, a query, or anything that could hide where it goes is
    /// refused: the key of a person is sent there.
    pub fn new(raw: &str) -> Result<Self, IssueError> {
        let invalid = || IssueError::InvalidAddress(raw.trim().to_owned());
        let (scheme, rest) = raw.trim().split_once("://").ok_or_else(invalid)?;
        let scheme = scheme.to_ascii_lowercase();
        let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
        let host = host.to_ascii_lowercase();
        let (name, port) = host.split_once(':').unwrap_or((&host, "80"));
        let name_ok = name.starts_with(|c: char| c.is_ascii_alphanumeric())
            && name.chars().all(|c| c.is_ascii_alphanumeric() || "-.".contains(c));
        let path = path.trim_end_matches('/');
        let path_ok = path.chars().all(|c| c.is_ascii_alphanumeric() || "-._~/".contains(c))
            && !path.split('/').any(|part| part == ".." || part == ".");
        if !["http", "https"].contains(&scheme.as_str())
            || !name_ok
            || port.parse::<u16>().is_err()
            || !path_ok
        {
            return Err(invalid());
        }
        let slash = if path.is_empty() { "" } else { "/" };
        let text = format!("{scheme}://{host}{slash}{path}");
        let key = name_of_key(&text).ok_or_else(invalid)?;
        Ok(Self { text, key })
    }

    /// The address.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Without the scheme, as people say it.
    #[must_use]
    pub fn host(&self) -> &str {
        let rest = self.text.split_once("://").map_or(self.text.as_str(), |(_, rest)| rest);
        rest.split('/').next().unwrap_or(rest)
    }

    /// Whether what is sent there is encrypted.
    #[must_use]
    pub fn is_encrypted(&self) -> bool {
        self.text.starts_with("https://")
    }

    /// Page of an issue.
    #[must_use]
    pub fn issue_page(&self, number: u64) -> String {
        format!("{}/issues/{number}", self.text)
    }

    /// Where the vault keeps the key of the person for this address, and only for it: two
    /// addresses never share a place.
    #[must_use]
    pub fn key_place(&self) -> SecretRef {
        SecretRef::new(SecretScope::Global, self.key.clone())
    }
}

/// None for an address too long to be the name of a key.
fn name_of_key(address: &str) -> Option<SecretKey> {
    let mut key = "ISSUE_TRACKER_".to_owned();
    for byte in address.bytes() {
        if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            key.push(char::from(byte.to_ascii_uppercase()));
        } else {
            write!(key, "_{byte:02X}").ok()?;
        }
    }
    SecretKey::new(key).ok()
}

impl fmt::Display for TrackerAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_is_kept_in_one_way() {
        let own = TrackerAddress::new(" HTTPS://Redmine.Example.com/app/ ").expect("address");
        assert_eq!(own.as_str(), "https://redmine.example.com/app");
        assert_eq!((own.host(), own.is_encrypted()), ("redmine.example.com", true));
        assert_eq!(own.issue_page(7), "https://redmine.example.com/app/issues/7");
        assert!(!TrackerAddress::new("http://10.0.0.2:3000").expect("address").is_encrypted());
    }

    #[test]
    fn an_address_that_could_hide_where_it_goes_is_refused() {
        for raw in [
            "redmine.example.com",
            "ftp://example.com",
            "https://",
            "https://good.com@evil.com",
            "https://good.com?x=1",
            "https://good.com/a#b",
            "https://good.com/../x",
            "https://good.com:port",
            "https://good com",
        ] {
            assert!(TrackerAddress::new(raw).is_err(), "{raw}");
        }
        assert!(TrackerAddress::new(&format!("https://{}.com", "a".repeat(200))).is_err());
    }

    #[test]
    fn two_addresses_never_share_the_place_of_a_key() {
        let place = |raw| TrackerAddress::new(raw).expect("address").key_place().canonical();
        let all = ["https://a-b.com", "https://a.b.com", "http://a.b.com", "https://a.b.com/x"];
        let places: std::collections::HashSet<_> = all.into_iter().map(place).collect();
        assert_eq!(places.len(), all.len());
    }
}
