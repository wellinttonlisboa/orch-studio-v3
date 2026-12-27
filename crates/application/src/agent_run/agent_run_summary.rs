//! [`AgentRunSummary`].

use std::collections::BTreeSet;

use domain::{
    AgentItemKind, AgentRunFailure, AgentRunRecord, AgentRunSnapshot, AgentUsage, ContextWindow,
};

/// A run in a list: enough to tell it from the others.
#[derive(Debug, Clone, PartialEq)]
pub struct AgentRunSummary {
    /// The run.
    pub snapshot: AgentRunSnapshot,
    /// What it used.
    pub usage: AgentUsage,
    /// How much of the memory of the model was taken at the end, when told.
    pub context: Option<ContextWindow>,
    /// Model that answered, when told.
    pub model: Option<String>,
    /// How many things it did, words aside.
    pub actions: u32,
    /// How many files it changed.
    pub changed_files: u32,
    /// Why it failed.
    pub failure: Option<AgentRunFailure>,
}

impl From<&AgentRunRecord> for AgentRunSummary {
    fn from(record: &AgentRunRecord) -> Self {
        let files: BTreeSet<&str> = record
            .log
            .items
            .iter()
            .filter_map(|item| match &item.kind {
                AgentItemKind::FileChange { files }
                    if item.state == domain::AgentItemState::Completed =>
                {
                    Some(files)
                }
                _ => None,
            })
            .flatten()
            .map(|file| file.path.as_str())
            .collect();
        let actions = record.log.items.iter().filter(|item| item.kind.is_action()).count();
        Self {
            snapshot: record.snapshot.clone(),
            usage: record.log.usage,
            context: record.log.context,
            model: record.log.model.clone(),
            actions: u32::try_from(actions).unwrap_or(u32::MAX),
            changed_files: u32::try_from(files.len()).unwrap_or(u32::MAX),
            failure: record.failure.clone(),
        }
    }
}
