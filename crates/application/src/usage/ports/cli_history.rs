//! [`CliHistory`].

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// How the reading of the history is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CliHistoryStatus {
    /// What was written since the last time is being read.
    pub reading: bool,
    /// Sessions that have been read.
    pub sessions: u32,
    /// End of the last reading since the app opened.
    pub read_at_unix_ms: Option<u64>,
}

/// What the CLIs keep on this computer of the work of the person. Of each answer only the moment,
/// the folder, the model and the tokens are taken: never what was said.
#[async_trait]
pub trait CliHistory: Send + Sync {
    /// Begins to read what is new, unless it is being read. Does not wait for the end.
    fn read_news(&self);

    /// How the reading is.
    async fn status(&self) -> Result<CliHistoryStatus, PortError>;

    /// Stops a reading and erases everything that was read. The files of the CLIs stay.
    async fn forget(&self) -> Result<(), PortError>;
}
