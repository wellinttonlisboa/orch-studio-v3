//! [`AttentionTarget`] deep-link for UI navigation.

use super::error::NotificationError;

/// Route the desktop shell should open for an attention item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttentionTarget {
    route: String,
    tab: Option<String>,
}

impl AttentionTarget {
    /// Creates a navigation target.
    pub fn new(route: impl Into<String>, tab: Option<String>) -> Result<Self, NotificationError> {
        let route = route.into();
        if route.trim().is_empty() || !route.starts_with('/') {
            return Err(NotificationError::InvalidAttentionTarget(route));
        }
        Ok(Self { route, tab })
    }

    /// App route path (for example `/board/card-1`).
    #[must_use]
    pub fn route(&self) -> &str {
        &self.route
    }

    /// Optional tab id inside a multi-tab view.
    #[must_use]
    pub fn tab(&self) -> Option<&str> {
        self.tab.as_deref()
    }
}
