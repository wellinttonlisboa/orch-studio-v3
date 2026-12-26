//! [`GetProviderUsageOverviewQuery`].

use orch_domain::UsageWindow;

/// Provider usage dashboard query.
#[derive(Debug, Clone)]
pub struct GetProviderUsageOverviewQuery {
    /// `window` input.
    pub window: UsageWindow,
    /// `project_id` input.
    pub project_id: Option<String>,
    /// `now_unix_ms` input.
    pub now_unix_ms: i64,
}
