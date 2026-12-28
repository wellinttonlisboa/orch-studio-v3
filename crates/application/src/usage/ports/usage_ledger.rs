//! [`UsageLedger`].

use async_trait::async_trait;
use domain::UsageRecord;

use super::WorkFolder;
use crate::shared::ports::PortError;

/// A record, with the folder of the work when it is not known of which project it is.
#[derive(Debug, Clone, PartialEq)]
pub struct LedgerEntry {
    /// The consumption.
    pub record: UsageRecord,
    /// Where it happened.
    pub folder: Option<WorkFolder>,
}

/// Everything that was consumed: runs of this app, and what was read from the CLIs.
#[async_trait]
pub trait UsageLedger: Send + Sync {
    /// Records from a moment on. What an agent of this app did is there once, even when its CLI
    /// kept it too.
    async fn since(&self, unix_ms: u64) -> Result<Vec<LedgerEntry>, PortError>;
}
