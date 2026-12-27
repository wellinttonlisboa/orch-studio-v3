//! Push subscription and attention feed errors.

use thiserror::Error;

/// Validation failures for notification models.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NotificationError {
    /// Subscription id failed slug validation.
    #[error("request.invalid_id: {0}")]
    InvalidSubscriptionId(String),

    /// Attention item id failed slug validation.
    #[error("request.invalid_id: {0}")]
    InvalidAttentionItemId(String),

    /// Push endpoint URL was invalid.
    #[error("notification.invalid_address: {0}")]
    InvalidPushEndpoint(String),

    /// Web push key material was empty.
    #[error("request.invalid_value: {0}")]
    InvalidPushKey(String),

    /// Attention kind token was unknown.
    #[error("request.invalid_value: {0}")]
    InvalidAttentionKind(String),

    /// Attention title was empty.
    #[error("request.invalid_name")]
    InvalidAttentionTitle(String),

    /// Attention severity token was unknown.
    #[error("request.invalid_value: {0}")]
    InvalidAttentionSeverity(String),

    /// Attention navigation target was invalid.
    #[error("request.invalid_value: {0}")]
    InvalidAttentionTarget(String),
}
