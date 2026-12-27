//! Record journal entry use case.

use crate::journal::ports::JournalEntryRepository;
use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::PortError;
use crate::vault::ports::VaultSecretRedactionSourcePort;
use domain::{JournalEntry, JournalEntryRecord, SecretRedactor, usd_to_micros};

/// Persists a journal row.
pub struct RecordJournalEntryQuery {
    /// Domain record payload.
    pub record: JournalEntryRecord,
}

/// Saved journal row.
pub struct RecordJournalEntryOutput {
    /// Persisted entry.
    pub entry: JournalEntry,
}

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

/// Appends a journal row with optional vault secret redaction.
pub struct RecordJournalEntryHandler<'a> {
    repo: &'a dyn JournalEntryRepository,
    privacy: &'a dyn UsagePrivacySettingsRepository,
    redaction_source: &'a dyn VaultSecretRedactionSourcePort,
}

impl<'a> RecordJournalEntryHandler<'a> {
    /// Creates a handler backed by outbound ports.
    pub const fn new(
        repo: &'a dyn JournalEntryRepository,
        privacy: &'a dyn UsagePrivacySettingsRepository,
        redaction_source: &'a dyn VaultSecretRedactionSourcePort,
    ) -> Self {
        Self { repo, privacy, redaction_source }
    }

    /// Persists a new journal row.
    pub async fn handle(
        &self,
        query: RecordJournalEntryQuery,
    ) -> Result<RecordJournalEntryOutput, PortError> {
        let privacy = self.privacy.load().await?;
        let mut record = normalize_economics(query.record);
        if privacy.redact_vault_secrets() {
            record = self.redact_record(record).await?;
        }
        let entry = self.repo.record(record).await?;
        Ok(RecordJournalEntryOutput { entry })
    }

    async fn redact_record(
        &self,
        mut record: JournalEntryRecord,
    ) -> Result<JournalEntryRecord, PortError> {
        let literals = self.redaction_source.load_redaction_literals().await?;
        let pairs: Vec<(String, String)> =
            literals.into_iter().map(|row| (row.reference_label, row.plaintext)).collect();
        let redactor = SecretRedactor::from_pairs(pairs);
        record.command_or_title = record.command_or_title.map(|words| redactor.redact(words));
        record.working_directory = redactor.redact(&record.working_directory);
        record.output_summary =
            record.output_summary.map(|text| text.map(|words| redactor.redact(words)));
        Ok(record)
    }
}

fn normalize_economics(mut record: JournalEntryRecord) -> JournalEntryRecord {
    if record.cost_usd_micros.is_none() {
        record.cost_usd_micros = usd_to_micros(record.cost_usd);
    }
    record
}

/// Persists a journal row through the redacting handler (shared entrypoint).
pub async fn record_with_redaction(
    deps: &JournalWriteDeps<'_>,
    record: JournalEntryRecord,
) -> Result<domain::JournalEntry, PortError> {
    let handler =
        RecordJournalEntryHandler::new(deps.journal, deps.usage_privacy, deps.vault_redaction);
    let out = handler.handle(RecordJournalEntryQuery { record }).await?;
    Ok(out.entry)
}
