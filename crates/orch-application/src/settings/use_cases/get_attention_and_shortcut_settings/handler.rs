//! [`GetAttentionAndShortcutSettingsHandler`].

use super::output::GetAttentionAndShortcutSettingsOutput;
use super::query::GetAttentionAndShortcutSettingsQuery;
use crate::settings::ports::AttentionShortcutSettingsRepository;
use crate::shared::ports::PortError;

pub struct GetAttentionAndShortcutSettingsHandler<'a> {
    settings: &'a dyn AttentionShortcutSettingsRepository,
}

impl<'a> GetAttentionAndShortcutSettingsHandler<'a> {
    #[must_use]
    pub const fn new(settings: &'a dyn AttentionShortcutSettingsRepository) -> Self {
        Self { settings }
    }

    pub async fn handle(
        &self,
        _query: GetAttentionAndShortcutSettingsQuery,
    ) -> Result<GetAttentionAndShortcutSettingsOutput, PortError> {
        let settings = self.settings.load().await?;
        Ok(GetAttentionAndShortcutSettingsOutput { settings })
    }
}
