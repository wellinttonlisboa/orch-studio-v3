//! Tests for [`super::handler::AuthorizeApiRequestHandler`].

use orch_domain::{
    ApiAccessDenial, ApiAccessPolicy, ApiExposure, DeviceId, DeviceRecord, PairingChallenge,
    RequestSource,
};

use super::failure::AuthorizeApiRequestFailure;
use super::handler::AuthorizeApiRequestHandler;
use super::query::AuthorizeApiRequestQuery;
use crate::devices::ports::{BearerTokenHasher, DeviceRegistry};
use crate::devices::use_cases::VerifyDeviceTokenHandler;
use crate::shared::ports::{Clock, PortError};

struct FixedClock;

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        "1970-01-01T00:00:00Z".to_owned()
    }

    fn unix_millis(&self) -> u64 {
        1_000
    }
}

struct StubHasher;

impl BearerTokenHasher for StubHasher {
    fn hash_hex(&self, token: &str) -> String {
        format!("hash:{token}")
    }

    fn verify(&self, token: &str, stored_hash_hex: &str) -> bool {
        self.hash_hex(token) == stored_hash_hex
    }
}

struct StubRegistry {
    readable: bool,
}

#[async_trait::async_trait]
impl DeviceRegistry for StubRegistry {
    async fn active_pairing_challenge(&self) -> Result<Option<PairingChallenge>, PortError> {
        Ok(None)
    }

    async fn save_pairing_challenge(&self, _challenge: &PairingChallenge) -> Result<(), PortError> {
        Ok(())
    }

    async fn pairing_challenge_by_code(
        &self,
        _code: &str,
    ) -> Result<Option<PairingChallenge>, PortError> {
        Ok(None)
    }

    async fn update_pairing_challenge(
        &self,
        _challenge: &PairingChallenge,
    ) -> Result<(), PortError> {
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<DeviceRecord>, PortError> {
        if !self.readable {
            return Err(PortError::Io("devices".to_owned()));
        }
        let id = DeviceId::new("dev_1").expect("id");
        Ok(vec![DeviceRecord::new_active(id, "Phone", "ios", "hash:device", 0).expect("device")])
    }

    async fn find_device(&self, _id: &DeviceId) -> Result<Option<DeviceRecord>, PortError> {
        Ok(None)
    }

    async fn save_device(&self, _device: &DeviceRecord) -> Result<(), PortError> {
        Ok(())
    }
}

async fn authorize(
    registry: StubRegistry,
    host: &str,
    bearer_token: Option<&str>,
    credential_required: bool,
) -> Result<(), AuthorizeApiRequestFailure> {
    let policy = ApiAccessPolicy::new(ApiExposure::Loopback, vec![]);
    AuthorizeApiRequestHandler::new(
        &policy,
        "hash:session",
        &StubHasher,
        VerifyDeviceTokenHandler::new(&registry, &StubHasher, &FixedClock),
    )
    .handle(AuthorizeApiRequestQuery {
        source: RequestSource { host: Some(host.to_owned()), ..RequestSource::default() },
        bearer_token: bearer_token.map(str::to_owned),
        credential_required,
    })
    .await
}

const HOST: &str = "127.0.0.1:9470";

fn denial(result: Result<(), AuthorizeApiRequestFailure>) -> Option<ApiAccessDenial> {
    match result {
        Err(AuthorizeApiRequestFailure::Denied(denial)) => Some(denial),
        _ => None,
    }
}

#[tokio::test]
async fn session_and_paired_device_tokens_are_accepted() {
    for token in ["session", "device"] {
        let result = authorize(StubRegistry { readable: true }, HOST, Some(token), true).await;
        assert!(result.is_ok(), "{token}");
    }
}

#[tokio::test]
async fn missing_and_unknown_tokens_are_told_apart() {
    let missing = authorize(StubRegistry { readable: true }, HOST, None, true).await;
    assert_eq!(denial(missing), Some(ApiAccessDenial::MissingCredential));
    let unknown = authorize(StubRegistry { readable: true }, HOST, Some("other"), true).await;
    assert_eq!(denial(unknown), Some(ApiAccessDenial::InvalidCredential));
}

#[tokio::test]
async fn source_rules_hold_even_with_a_valid_token_or_a_public_route() {
    for (token, required) in [(Some("session"), true), (None, false)] {
        let result =
            authorize(StubRegistry { readable: true }, "evil.example", token, required).await;
        assert_eq!(denial(result), Some(ApiAccessDenial::UntrustedHost));
    }
}

#[tokio::test]
async fn access_stays_closed_when_devices_cannot_be_read() {
    let result = authorize(StubRegistry { readable: false }, HOST, Some("other"), true).await;
    assert!(matches!(result, Err(AuthorizeApiRequestFailure::Port(PortError::Io(_)))));
}
