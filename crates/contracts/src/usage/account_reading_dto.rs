use application::usage::ports::{AccountReading, AccountReadingState};
use serde::Serialize;
use specta::Type;

/// How the last reading of an account ended.
#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum AccountReadingStateDto {
    /// Everything came, or nothing was asked yet.
    Read,
    /// Nobody is signed in to the CLI.
    SignedOut,
    /// The account did not answer.
    Failed,
}

/// The account of a CLI that keeps no tokens on this computer.
#[derive(Debug, Clone, Serialize, Type)]
pub struct AccountReadingDto {
    /// Slug of the CLI.
    pub provider: String,
    /// How the last reading ended.
    pub state: AccountReadingStateDto,
    /// Until when everything is known.
    #[specta(type = Option<f64>)]
    pub read_at_unix_ms: Option<u64>,
}

impl From<AccountReading> for AccountReadingDto {
    fn from(value: AccountReading) -> Self {
        Self {
            provider: value.provider,
            state: match value.state {
                AccountReadingState::Read => AccountReadingStateDto::Read,
                AccountReadingState::SignedOut => AccountReadingStateDto::SignedOut,
                AccountReadingState::Failed => AccountReadingStateDto::Failed,
            },
            read_at_unix_ms: value.read_at_unix_ms,
        }
    }
}
