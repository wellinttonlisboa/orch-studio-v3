//! Tests for [`super::handler::CompleteDevicePairingHandler`].

use std::sync::atomic::{AtomicUsize, Ordering};

use orch_domain::{DeviceId, DeviceRecord, PairingChallenge};

use super::handler::CompleteDevicePairingHandler;
use super::query::CompleteDevicePairingQuery;
use crate::devices::ports::{BearerTokenHasher, DeviceEntropy, DeviceRegistry};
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

struct StubEntropy;

impl DeviceEntropy for StubEntropy {
    fn pairing_code(&self) -> String {
        "unused".to_owned()
    }

    fn bearer_token(&self) -> String {
        "tok".to_owned()
    }

    fn device_id(&self) -> String {
        "device-1".to_owned()
    }

    fn subscription_id(&self) -> String {
        "sub".to_owned()
    }
}

struct StubHasher;

impl BearerTokenHasher for StubHasher {
    fn hash_hex(&self, _token: &str) -> String {
        "abc".repeat(8)
    }

    fn verify(&self, token: &str, stored_hash_hex: &str) -> bool {
        self.hash_hex(token) == stored_hash_hex
    }
}

struct StubRegistry {
    challenge: PairingChallenge,
    updates: AtomicUsize,
    saves: AtomicUsize,
}

impl StubRegistry {
    fn new(challenge: PairingChallenge) -> Self {
        Self { challenge, updates: AtomicUsize::new(0), saves: AtomicUsize::new(0) }
    }
}

#[async_trait::async_trait]
impl DeviceRegistry for StubRegistry {
    async fn active_pairing_challenge(&self) -> Result<Option<PairingChallenge>, PortError> {
        Ok(Some(self.challenge.clone()))
    }

    async fn save_pairing_challenge(&self, _challenge: &PairingChallenge) -> Result<(), PortError> {
        Ok(())
    }

    async fn pairing_challenge_by_code(
        &self,
        code: &str,
    ) -> Result<Option<PairingChallenge>, PortError> {
        if code == self.challenge.code() { Ok(Some(self.challenge.clone())) } else { Ok(None) }
    }

    async fn update_pairing_challenge(
        &self,
        challenge: &PairingChallenge,
    ) -> Result<(), PortError> {
        self.updates.fetch_add(1, Ordering::SeqCst);
        assert!(challenge.consumed());
        Ok(())
    }

    async fn list_devices(&self) -> Result<Vec<DeviceRecord>, PortError> {
        Ok(vec![])
    }

    async fn find_device(&self, _id: &DeviceId) -> Result<Option<DeviceRecord>, PortError> {
        Ok(None)
    }

    async fn save_device(&self, _device: &DeviceRecord) -> Result<(), PortError> {
        self.saves.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

#[tokio::test]
async fn invalid_name_does_not_consume_pairing_code() {
    let challenge = PairingChallenge::new("pair-code", 9_999).expect("challenge");
    let registry = StubRegistry::new(challenge);
    let handler =
        CompleteDevicePairingHandler::new(&registry, &StubEntropy, &StubHasher, &FixedClock);

    let err = handler
        .handle(CompleteDevicePairingQuery {
            code: "pair-code".to_owned(),
            name: "   ".to_owned(),
            platform: "desktop".to_owned(),
        })
        .await
        .expect_err("validation");

    assert!(matches!(err, PortError::Validation(_)));
    assert_eq!(registry.updates.load(Ordering::SeqCst), 0);
    assert_eq!(registry.saves.load(Ordering::SeqCst), 0);
}
