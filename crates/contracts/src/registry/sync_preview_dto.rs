//! Sync preview transport contract.

use domain::SyncPreview;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Incoming commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct IncomingCommitDto {
    /// SHA.
    pub sha: String,
    /// Short SHA.
    pub sha_short: String,
    /// Layer.
    pub layer: String,
    /// Summary.
    pub summary: String,
    /// Author.
    pub author: String,
    /// Time.
    #[specta(type = f64)]
    pub committed_at_unix_ms: u64,
}

/// Item change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SyncChangeDto {
    /// Kind.
    pub kind: String,
    /// Slug.
    pub slug: String,
    /// Origin.
    pub origin: String,
    /// added, changed, removed.
    pub change: String,
    /// Version before.
    pub from_version: Option<String>,
    /// Version after.
    pub to_version: Option<String>,
    /// Local override stays.
    pub local_override_preserved: bool,
}

/// Executable change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ExecutableChangeDto {
    /// Slug.
    pub slug: String,
    /// Layer.
    pub layer: String,
    /// Previous command.
    pub before: Option<String>,
    /// Incoming command.
    pub after: String,
    /// Content hash.
    pub hash: String,
    /// New hook.
    pub is_new: bool,
}

/// Lockfile line preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LockfilePreviewDto {
    /// Current text.
    pub current: String,
    /// Proposed text.
    pub proposed: String,
}

/// Sync preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SyncPreviewDto {
    /// Fetch time.
    #[specta(type = f64)]
    pub fetched_at_unix_ms: u64,
    /// Registries with updates.
    pub registries_with_updates: u32,
    /// Layers that stay.
    pub up_to_date_layers: Vec<String>,
    /// Incoming commits.
    pub incoming_commits: Vec<IncomingCommitDto>,
    /// Changes.
    pub changes: Vec<SyncChangeDto>,
    /// Executable changes.
    pub executable_changes: Vec<ExecutableChangeDto>,
    /// Lockfile preview.
    pub lockfile: LockfilePreviewDto,
}

fn layer_name(layer: domain::RegistryLayer) -> String {
    match layer {
        domain::RegistryLayer::Organization => "organization".to_owned(),
        domain::RegistryLayer::User => "user".to_owned(),
        domain::RegistryLayer::Workspace => "workspace".to_owned(),
    }
}

fn render_lock(lock: &domain::RegistryLock) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    for entry in lock.entries() {
        out.push_str("[[registries]]\n");
        let _ = writeln!(out, "layer = \"{}\"", entry.layer().lock_id());
        let _ = writeln!(out, "url = \"{}\"", entry.url().as_str());
        let _ = writeln!(out, "ref = \"{}\"", entry.git_ref().as_str());
        let _ = writeln!(out, "commit = \"{}\"\n", entry.commit().as_str());
    }
    out
}

impl From<SyncPreview> for SyncPreviewDto {
    fn from(value: SyncPreview) -> Self {
        Self {
            fetched_at_unix_ms: value.fetched_at_unix_ms(),
            registries_with_updates: value.registries_with_updates(),
            up_to_date_layers: value.up_to_date_layers().iter().copied().map(layer_name).collect(),
            incoming_commits: value
                .incoming_commits()
                .iter()
                .map(|commit| IncomingCommitDto {
                    sha: commit.sha().as_str().to_owned(),
                    sha_short: commit.sha().short().to_owned(),
                    layer: layer_name(commit.layer()),
                    summary: commit.summary().to_owned(),
                    author: commit.author().to_owned(),
                    committed_at_unix_ms: commit.committed_at_unix_ms(),
                })
                .collect(),
            changes: value
                .changes()
                .iter()
                .map(|change| SyncChangeDto {
                    kind: change.kind().as_str().to_owned(),
                    slug: change.slug().as_str().to_owned(),
                    origin: change.origin().as_str().to_owned(),
                    change: change.change().as_str().to_owned(),
                    from_version: change.from_version().map(|v| v.as_str().to_owned()),
                    to_version: change.to_version().map(|v| v.as_str().to_owned()),
                    local_override_preserved: change.local_override_preserved(),
                })
                .collect(),
            executable_changes: value
                .executable_changes()
                .iter()
                .map(|change| ExecutableChangeDto {
                    slug: change.slug().as_str().to_owned(),
                    layer: layer_name(change.layer()),
                    before: change.before().map(str::to_owned),
                    after: change.after().to_owned(),
                    hash: change.hash().as_str().to_owned(),
                    is_new: change.is_new(),
                })
                .collect(),
            lockfile: LockfilePreviewDto {
                current: render_lock(value.current_lock()),
                proposed: render_lock(value.proposed_lock()),
            },
        }
    }
}
