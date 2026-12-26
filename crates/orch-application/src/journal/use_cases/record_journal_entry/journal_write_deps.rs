//! Injected ports for redacting journal writes.

use crate::journal::ports::JournalEntryRepository;
use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::vault::ports::VaultSecretRedactionSourcePort;

/// Journal persistence plus vault redaction and privacy settings.
pub struct JournalWriteDeps<'a> {
    /// Journal row store.
    pub journal: &'a dyn JournalEntryRepository,
    /// Usage privacy toggles (`redact_vault_secrets`, …).
    pub usage_privacy: &'a dyn UsagePrivacySettingsRepository,
    /// Loads vault literals for redaction.
    pub vault_redaction: &'a dyn VaultSecretRedactionSourcePort,
}

impl<'a> JournalWriteDeps<'a> {
    /// Groups ports used when appending journal rows.
    #[must_use]
    pub const fn new(
        journal: &'a dyn JournalEntryRepository,
        usage_privacy: &'a dyn UsagePrivacySettingsRepository,
        vault_redaction: &'a dyn VaultSecretRedactionSourcePort,
    ) -> Self {
        Self { journal, usage_privacy, vault_redaction }
    }
}
