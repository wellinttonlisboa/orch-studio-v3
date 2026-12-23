//! [`RegisterPushSubscriptionHandler`].

use orch_domain::{DeviceId, PushSubscription, SubscriptionId};

use super::output::RegisterPushSubscriptionOutput;
use super::query::RegisterPushSubscriptionQuery;
use crate::devices::ports::DeviceEntropy;
use crate::notifications::ports::PushSubscriptionRepository;
use crate::shared::ports::{Clock, PortError};

/// Registers a web push subscription.
pub struct RegisterPushSubscriptionHandler<'a> {
    repo: &'a dyn PushSubscriptionRepository,
    entropy: &'a dyn DeviceEntropy,
    clock: &'a dyn Clock,
}

impl<'a> RegisterPushSubscriptionHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        repo: &'a dyn PushSubscriptionRepository,
        entropy: &'a dyn DeviceEntropy,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { repo, entropy, clock }
    }

    /// Persists a new subscription with a generated id.
    pub async fn handle(
        &self,
        query: RegisterPushSubscriptionQuery,
    ) -> Result<RegisterPushSubscriptionOutput, PortError> {
        let now = i64::try_from(self.clock.unix_millis())
            .map_err(|e| PortError::Repository(format!("clock millis: {e}")))?;
        let device_id = match query.device_id {
            None => None,
            Some(raw) => {
                let id = DeviceId::new(raw).map_err(|e| PortError::Validation(e.to_string()))?;
                Some(id)
            }
        };
        let id = SubscriptionId::new(self.entropy.subscription_id())
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let subscription = PushSubscription::new(
            id,
            device_id,
            query.endpoint,
            query.p256dh,
            query.auth_secret,
            now,
        )
        .map_err(|e| PortError::Validation(e.to_string()))?;
        self.repo.save(&subscription).await?;
        Ok(RegisterPushSubscriptionOutput { subscription })
    }
}
