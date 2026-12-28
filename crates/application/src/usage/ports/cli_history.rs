//! [`CliHistory`].

use async_trait::async_trait;

use crate::shared::ports::PortError;

/// How the last reading of an account ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountReadingState {
    /// Everything came, or nothing was asked yet.
    Read,
    /// Nobody is signed in to the CLI.
    SignedOut,
    /// The account did not answer.
    Failed,
}

/// The account of a CLI that keeps no tokens on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountReading {
    /// Slug of the CLI.
    pub provider: String,
    /// How the last reading ended.
    pub state: AccountReadingState,
    /// Until when everything is known.
    pub read_at_unix_ms: Option<u64>,
}

/// How the reading of the history is.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CliHistoryStatus {
    /// What was written since the last time is being read.
    pub reading: bool,
    /// Sessions that have been read.
    pub sessions: u32,
    /// End of the last reading since the app opened.
    pub read_at_unix_ms: Option<u64>,
    /// Accounts of the installed CLIs that are read.
    pub accounts: Vec<AccountReading>,
}

/// What the CLIs keep of the work of the person, on this computer or in their account.
///
/// Of each answer only the moment, the folder, the model, the tokens and the cost are
/// taken: never what was said.
#[async_trait]
pub trait CliHistory: Send + Sync {
    /// Begins to read what is new, unless it is being read. Does not wait for the end. An account
    /// that was read some minutes ago is asked again only when it must be `fresh`.
    fn read_news(&self, fresh: bool);

    /// How the reading is.
    async fn status(&self) -> Result<CliHistoryStatus, PortError>;

    /// Stops a reading and erases everything that was read. The files of the CLIs stay.
    async fn forget(&self) -> Result<(), PortError>;
}
