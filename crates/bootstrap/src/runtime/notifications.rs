//! Paired devices and attention.

use super::Runtime;
use super::foundation::Foundation;
use application::devices::ports::{BearerTokenHasher, DeviceEntropy, DeviceRegistry};
use application::notifications::ports::{
    AttentionAcknowledgementRepository, PushSubscriptionRepository,
};
use application::notifications::use_cases::{
    ListAttentionFeedHandler, ListProjectAttentionItemsDependencies,
    ListProjectAttentionItemsHandler,
};
use infrastructure::devices::{SecureDeviceEntropy, Sha256BearerTokenHasher, SqliteDeviceRegistry};
use infrastructure::notifications::{
    SqliteAttentionAcknowledgementRepository, SqlitePushSubscriptionRepository,
};
use std::sync::Arc;

/// Paired devices and attention.
pub(super) struct NotificationsPorts {
    pub(super) device_registry: Arc<dyn DeviceRegistry>,
    pub(super) device_entropy: Arc<dyn DeviceEntropy>,
    pub(super) bearer_token_hasher: Arc<dyn BearerTokenHasher>,
    pub(super) push_subscriptions: Arc<dyn PushSubscriptionRepository>,
    pub(super) attention_acks: Arc<dyn AttentionAcknowledgementRepository>,
}

impl NotificationsPorts {
    pub(super) fn wire(base: &Foundation) -> Self {
        let device_registry: Arc<dyn DeviceRegistry> =
            Arc::new(SqliteDeviceRegistry::new(base.database.clone()));
        let device_entropy: Arc<dyn DeviceEntropy> = Arc::new(SecureDeviceEntropy);
        let bearer_token_hasher: Arc<dyn BearerTokenHasher> = Arc::new(Sha256BearerTokenHasher);
        let push_subscriptions: Arc<dyn PushSubscriptionRepository> =
            Arc::new(SqlitePushSubscriptionRepository::new(base.database.clone()));
        let attention_acks: Arc<dyn AttentionAcknowledgementRepository> =
            Arc::new(SqliteAttentionAcknowledgementRepository::new(base.database.clone()));
        Self {
            device_registry,
            device_entropy,
            bearer_token_hasher,
            push_subscriptions,
            attention_acks,
        }
    }
}

impl Runtime {
    /// Paired device registry.
    #[must_use]
    pub fn device_registry(&self) -> &dyn DeviceRegistry {
        self.notifications.device_registry.as_ref()
    }

    /// Cryptographic id/token generator for devices and push subscriptions.
    #[must_use]
    pub fn device_entropy(&self) -> &dyn DeviceEntropy {
        self.notifications.device_entropy.as_ref()
    }

    /// Bearer token hasher and verifier.
    #[must_use]
    pub fn bearer_token_hasher(&self) -> &dyn BearerTokenHasher {
        self.notifications.bearer_token_hasher.as_ref()
    }

    /// Web push subscription store.
    #[must_use]
    pub fn push_subscriptions(&self) -> &dyn PushSubscriptionRepository {
        self.notifications.push_subscriptions.as_ref()
    }

    /// Attention feed acknowledgement store.
    #[must_use]
    pub fn attention_acks(&self) -> &dyn AttentionAcknowledgementRepository {
        self.notifications.attention_acks.as_ref()
    }

    /// Attention feed aggregator across projects.
    #[must_use]
    pub fn list_attention_feed_handler(&self) -> ListAttentionFeedHandler<'_> {
        ListAttentionFeedHandler::new(
            self.projects(),
            self.boards(),
            self.approvals(),
            self.agent_questions(),
            self.evaluate_card_gates_handler(),
            self.attention_acks(),
            self.clock(),
        )
    }

    /// Project-scoped attention queue for the active workspace.
    #[must_use]
    pub fn list_project_attention_items_handler(&self) -> ListProjectAttentionItemsHandler<'_> {
        ListProjectAttentionItemsHandler::from_dependencies(ListProjectAttentionItemsDependencies {
            projects: self.projects(),
            boards: self.boards(),
            situations: self.card_situations(),
            rollouts: self.card_rollouts(),
            runs: self.agent_run_registry(),
            sessions: self.agent_sessions(),
            approvals: self.approvals(),
            questions: self.agent_questions(),
            acknowledgements: self.attention_acks(),
            clock: self.clock(),
        })
    }
}
