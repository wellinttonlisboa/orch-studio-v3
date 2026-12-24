//! Push subscription and attention feed errors.

use thiserror::Error;

/// Validation failures for notification models.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum NotificationError {
    /// Subscription id failed slug validation.
    #[error("invalid subscription id: {0}")]
    InvalidSubscriptionId(String),

    /// Attention item id failed slug validation.
    #[error("invalid attention item id: {0}")]
    InvalidAttentionItemId(String),

    /// Push endpoint URL was invalid.
    #[error("invalid push endpoint: {0}")]
    InvalidPushEndpoint(String),

    /// Web push key material was empty.
    #[error("invalid push key: {0}")]
    InvalidPushKey(String),

    /// Attention kind token was unknown.
    #[error("invalid attention kind: {0}")]
    InvalidAttentionKind(String),

    /// Attention title was empty.
    #[error("invalid attention title: {0}")]
    InvalidAttentionTitle(String),

    /// Attention severity token was unknown.
    #[error("invalid attention severity: {0}")]
    InvalidAttentionSeverity(String),

    /// Attention navigation target was invalid.
    #[error("invalid attention target: {0}")]
    InvalidAttentionTarget(String),
}
