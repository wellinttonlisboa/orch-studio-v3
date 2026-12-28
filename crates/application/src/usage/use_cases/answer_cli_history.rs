//! [`AnswerCliHistoryHandler`].

use domain::CliHistoryPermission;

use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::PortError;
use crate::usage::ports::CliHistory;

/// The answer of the person about the history of the CLIs.
#[derive(Debug, Clone, Copy)]
pub struct AnswerCliHistoryCommand {
    /// Whether it may be read.
    pub allowed: bool,
}

/// Keeps the answer. A yes begins the reading; a no erases what was read.
pub struct AnswerCliHistoryHandler<'a> {
    settings: &'a dyn UsagePrivacySettingsRepository,
    history: &'a dyn CliHistory,
}

impl<'a> AnswerCliHistoryHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        settings: &'a dyn UsagePrivacySettingsRepository,
        history: &'a dyn CliHistory,
    ) -> Self {
        Self { settings, history }
    }

    /// Runs the use case.
    pub async fn handle(&self, command: AnswerCliHistoryCommand) -> Result<(), PortError> {
        let answer = if command.allowed {
            CliHistoryPermission::Allowed
        } else {
            CliHistoryPermission::Refused
        };
        // The answer goes first: nothing starts to read again after the erasing.
        self.settings.save(&self.settings.load().await?.with_cli_history(answer)).await?;
        if command.allowed {
            self.history.read_news(true);
            return Ok(());
        }
        self.history.forget().await
    }
}
