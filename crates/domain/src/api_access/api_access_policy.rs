//! [`ApiAccessPolicy`].

use std::net::Ipv4Addr;

use super::{ApiAccessDenial, ApiExposure, RequestSource, TrustedOrigin};

/// Rules every request must meet before its credential is looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiAccessPolicy {
    exposure: ApiExposure,
    trusted_origins: Vec<TrustedOrigin>,
}

impl ApiAccessPolicy {
    /// Builds the policy for one running API.
    pub const fn new(exposure: ApiExposure, trusted_origins: Vec<TrustedOrigin>) -> Self {
        Self { exposure, trusted_origins }
    }

    /// Browser origins allowed to call the API.
    pub fn trusted_origins(&self) -> &[TrustedOrigin] {
        &self.trusted_origins
    }

    /// Refuses requests aimed at another host name or sent by an untrusted page.
    pub fn check_source(&self, source: &RequestSource) -> Result<(), ApiAccessDenial> {
        if self.exposure == ApiExposure::Loopback
            && !source.host.as_deref().is_some_and(names_loopback)
        {
            return Err(ApiAccessDenial::UntrustedHost);
        }
        let trusted = source.origin.as_deref().map_or(!source.cross_origin, |origin| {
            self.trusted_origins.iter().any(|trusted| trusted.matches(origin))
        });
        if trusted { Ok(()) } else { Err(ApiAccessDenial::UntrustedOrigin) }
    }
}

fn names_loopback(host: &str) -> bool {
    if let Some(bracketed) = host.strip_prefix('[') {
        return bracketed.split_once(']').is_some_and(|(address, _)| address == "::1");
    }
    let name = host.split_once(':').map_or(host, |(name, _)| name);
    name.eq_ignore_ascii_case("localhost")
        || name.parse::<Ipv4Addr>().is_ok_and(|address| address.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::ApiAccessPolicy;
    use crate::api_access::{ApiAccessDenial, ApiExposure, RequestSource, TrustedOrigin};

    fn policy(exposure: ApiExposure) -> ApiAccessPolicy {
        let origin = TrustedOrigin::parse("http://127.0.0.1:5173").expect("origin");
        ApiAccessPolicy::new(exposure, vec![origin])
    }

    fn source(host: &str, origin: Option<&str>, cross_origin: bool) -> RequestSource {
        RequestSource {
            host: Some(host.to_owned()),
            origin: origin.map(str::to_owned),
            cross_origin,
        }
    }

    #[test]
    fn loopback_accepts_only_names_of_this_machine() {
        let policy = policy(ApiExposure::Loopback);
        for host in ["127.0.0.1:9470", "127.0.0.1", "LOCALHOST:9470", "[::1]:9470"] {
            assert_eq!(policy.check_source(&source(host, None, false)), Ok(()), "{host}");
        }
        for host in ["evil.example:9470", "127.0.0.1.evil.example", "localhost.evil", "", "[::1"] {
            assert_eq!(
                policy.check_source(&source(host, None, false)),
                Err(ApiAccessDenial::UntrustedHost),
                "{host}"
            );
        }
        assert_eq!(
            policy.check_source(&RequestSource::default()),
            Err(ApiAccessDenial::UntrustedHost)
        );
    }

    #[test]
    fn network_exposure_accepts_any_host_name() {
        let policy = policy(ApiExposure::Network);
        assert_eq!(policy.check_source(&source("studio.lan:9470", None, false)), Ok(()));
    }

    #[test]
    fn only_trusted_pages_pass() {
        let policy = policy(ApiExposure::Loopback);
        let host = "127.0.0.1:9470";
        assert_eq!(policy.check_source(&source(host, Some("http://127.0.0.1:5173"), true)), Ok(()));
        for origin in ["https://evil.example", "null", "http://127.0.0.1:3000"] {
            assert_eq!(
                policy.check_source(&source(host, Some(origin), true)),
                Err(ApiAccessDenial::UntrustedOrigin),
                "{origin}"
            );
        }
    }

    #[test]
    fn a_cross_origin_request_without_origin_is_refused() {
        let policy = policy(ApiExposure::Loopback);
        assert_eq!(
            policy.check_source(&source("127.0.0.1:9470", None, true)),
            Err(ApiAccessDenial::UntrustedOrigin)
        );
    }
}
