//! Enriched project hub row on the wire.

use domain::ProjectHubEntry;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Git metadata for a hub card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectHubGitDto {
    /// `.git` directory present.
    pub has_git: bool,
    /// Current branch.
    pub current_branch: Option<String>,
    /// Dirty path count.
    pub dirty_change_count: u32,
    /// Linked worktree count.
    pub worktree_count: u32,
    /// Working tree clean flag.
    pub is_clean: bool,
    /// Configured or suggested base branch.
    pub base_branch: Option<String>,
    /// Default remote name.
    pub default_remote: Option<String>,
    /// Local branch names for searchable pickers.
    pub local_branches: Vec<String>,
    /// Remote branch short names.
    pub remote_branches: Vec<String>,
}

/// Doctor rollup for hub cards.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectHubDoctorDto {
    /// `ok`, `warning`, or `error`.
    pub level: String,
    /// Passed checks.
    pub pass_count: u32,
    /// Warning checks.
    pub warn_count: u32,
    /// Failed checks.
    pub fail_count: u32,
    /// Total checks.
    pub total_count: u32,
    /// Id of the first of the worst checks, when any did not pass.
    pub worst: Option<String>,
}

/// Operational counters on a hub card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectHubCountsDto {
    /// Non-done board cards.
    pub active_cards: u32,
    /// Vault secrets configured.
    pub vault_secret_count: u32,
    /// Active agent sessions.
    pub active_agent_sessions: u32,
}

/// Code Studio layout markers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectHubLayoutDto {
    /// `.code/` initialized.
    pub initialized: bool,
    /// Spec-kit markers present.
    pub spec_kit_detected: bool,
    /// Monochrome pill label.
    pub hub_label: String,
    /// Constitution file resolved.
    pub has_constitution: bool,
    /// Constitution source token.
    pub constitution_source: Option<String>,
}

/// Cards of a stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct StageCardsDto {
    /// Stage token.
    pub stage: String,
    /// How many.
    pub count: u32,
}

/// Hub list row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ProjectHubEntryDto {
    /// Stable project id.
    pub id: String,
    /// Display label.
    pub display_name: String,
    /// Workspace root path.
    pub path: String,
    /// Short path for cards.
    pub short_path: String,
    /// Favorite flag.
    pub favorite: bool,
    /// Last opened timestamp.
    pub last_opened_at: Option<String>,
    /// Relative activity label.
    pub last_activity_label: Option<String>,
    /// Cached health slug.
    pub health_status: String,
    /// Needs attention filter flag.
    pub needs_attention: bool,
    /// Git metadata.
    pub git: ProjectHubGitDto,
    /// Code Studio layout metadata.
    pub layout: ProjectHubLayoutDto,
    /// Doctor rollup.
    pub doctor: ProjectHubDoctorDto,
    /// Operational counters.
    pub counts: ProjectHubCountsDto,
    /// Names of what it is written with.
    pub stacks: Vec<String>,
    /// Cards of each stage that has any, in order. The delivered ones are not here.
    pub cards_by_stage: Vec<StageCardsDto>,
}

impl From<ProjectHubEntry> for ProjectHubEntryDto {
    fn from(value: ProjectHubEntry) -> Self {
        Self::from(&value)
    }
}

impl From<&ProjectHubEntry> for ProjectHubEntryDto {
    fn from(value: &ProjectHubEntry) -> Self {
        let project = value.project();
        let catalog = project.catalog();
        let git = value.git();
        let layout = value.layout();
        let doctor = value.doctor();
        let counts = value.counts();

        let constitution_source = layout.constitution_source().map(|source| match source {
            domain::ConstitutionSource::Project => "project".to_owned(),
            domain::ConstitutionSource::SpecKit => "spec_kit".to_owned(),
        });

        Self {
            id: project.id().as_str().to_owned(),
            display_name: project.display_name().as_str().to_owned(),
            path: project.path().as_str().to_owned(),
            short_path: shorten_path(project.path().as_str()),
            favorite: catalog.favorite(),
            last_opened_at: catalog.last_opened_at().map(str::to_owned),
            last_activity_label: value.last_activity_label().map(str::to_owned),
            health_status: catalog.health_status().as_str().to_owned(),
            needs_attention: value.needs_attention(),
            git: ProjectHubGitDto {
                has_git: git.has_git(),
                current_branch: git.current_branch().map(str::to_owned),
                dirty_change_count: git.dirty_change_count(),
                worktree_count: git.worktree_count(),
                is_clean: git.is_clean(),
                base_branch: value.configured_base_branch().map(str::to_owned),
                default_remote: git.default_remote().map(str::to_owned),
                local_branches: git.local_branches().to_vec(),
                remote_branches: git.remote_branches().to_vec(),
            },
            layout: ProjectHubLayoutDto {
                initialized: layout.initialized(),
                spec_kit_detected: layout.spec_kit().detected(),
                hub_label: value.hub_label().as_str().to_owned(),
                has_constitution: layout.has_constitution(),
                constitution_source,
            },
            doctor: ProjectHubDoctorDto {
                level: doctor.level().as_str().to_owned(),
                pass_count: doctor.pass_count(),
                warn_count: doctor.warn_count(),
                fail_count: doctor.fail_count(),
                total_count: doctor.total_count(),
                worst: doctor.worst().map(|own| own.as_str().to_owned()),
            },
            counts: ProjectHubCountsDto {
                active_cards: counts.active_cards(),
                vault_secret_count: counts.vault_secret_count(),
                active_agent_sessions: counts.active_agent_sessions(),
            },
            stacks: value.stacks().iter().map(|own| own.label().to_owned()).collect(),
            cards_by_stage: value
                .cards_by_stage()
                .iter()
                .map(|(stage, count)| StageCardsDto {
                    stage: stage.as_str().to_owned(),
                    count: *count,
                })
                .collect(),
        }
    }
}

fn shorten_path(full: &str) -> String {
    if let Ok(home) = std::env::var("HOME")
        && let Some(rest) = full.strip_prefix(&home)
    {
        let trimmed = rest.strip_prefix('/').unwrap_or(rest);
        return format!("~/{trimmed}");
    }
    if full.len() > 48 {
        let tail = &full[full.len().saturating_sub(40)..];
        return format!("…{tail}");
    }
    full.to_owned()
}
