//! Rollout DTOs for homolog → production APIs.

use orch_domain::{Card, CardRolloutRecord, RolloutDeployment, RolloutValidationItem};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Deployment summary for one environment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RolloutDeploymentDto {
    /// `homolog` or `production`.
    pub environment: String,
    /// Version label.
    pub version: String,
    /// Feature flag key.
    pub feature_flag: String,
    /// Rollout percentage (`0`–`100`).
    pub rollout_percentage: u8,
    /// Optional pipeline URL.
    pub pipeline_url: Option<String>,
    /// Deployment status token.
    pub status: String,
    /// Deploy timestamp (RFC3339) when set.
    pub deployed_at: Option<String>,
    /// Operator notes.
    pub notes: String,
}

/// Homolog validation checklist row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RolloutValidationItemDto {
    /// Stable row id.
    pub id: String,
    /// `criterion` or `regression`.
    pub kind: String,
    /// Display code (e.g. `CRITERION-1`).
    pub code: String,
    /// Human-readable label.
    pub label: String,
    /// `pending`, `passed`, or `failed`.
    pub status: String,
    /// Evidence note.
    pub evidence_note: String,
}

/// Rollout aggregate for a card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardRolloutDto {
    /// Card id.
    pub card_id: String,
    /// Homolog deployment when recorded.
    pub homolog: Option<RolloutDeploymentDto>,
    /// Production deployment when recorded.
    pub production: Option<RolloutDeploymentDto>,
    /// Validation checklist rows.
    pub validations: Vec<RolloutValidationItemDto>,
    /// Whether release notes were generated.
    pub release_notes_generated: bool,
    /// Whether postmortem was generated.
    pub postmortem_generated: bool,
    /// Whether `release.md` exists.
    pub has_release_markdown: bool,
    /// Whether `postmortem.md` exists.
    pub has_postmortem_markdown: bool,
    /// Hotfix cards require postmortem on completion.
    pub requires_postmortem: bool,
}

/// Parts for mapping application output to [`CardRolloutDto`].
#[derive(Debug, Clone)]
pub struct CardRolloutParts {
    /// Domain rollout record.
    pub record: CardRolloutRecord,
    /// `release.md` presence.
    pub has_release_markdown: bool,
    /// `postmortem.md` presence.
    pub has_postmortem_markdown: bool,
    /// Hotfix flag.
    pub requires_postmortem: bool,
}

impl From<CardRolloutParts> for CardRolloutDto {
    fn from(parts: CardRolloutParts) -> Self {
        let record = parts.record;
        Self {
            card_id: record.card_id().as_str().to_owned(),
            homolog: record.homolog().map(RolloutDeploymentDto::from_domain),
            production: record.production().map(RolloutDeploymentDto::from_domain),
            validations: record
                .validations()
                .iter()
                .map(RolloutValidationItemDto::from_domain)
                .collect(),
            release_notes_generated: record.release_notes_generated(),
            postmortem_generated: record.postmortem_generated(),
            has_release_markdown: parts.has_release_markdown,
            has_postmortem_markdown: parts.has_postmortem_markdown,
            requires_postmortem: parts.requires_postmortem,
        }
    }
}

impl From<&RolloutDeployment> for RolloutDeploymentDto {
    fn from(dep: &RolloutDeployment) -> Self {
        Self::from_domain(dep)
    }
}

impl RolloutDeploymentDto {
    fn from_domain(dep: &RolloutDeployment) -> Self {
        Self {
            environment: dep.environment().as_str().to_owned(),
            version: dep.version().to_owned(),
            feature_flag: dep.feature_flag().to_owned(),
            rollout_percentage: dep.rollout_percentage().value(),
            pipeline_url: dep.pipeline_url().map(|url| url.as_str().to_owned()),
            status: dep.status().as_str().to_owned(),
            deployed_at: dep.deployed_at().map(str::to_owned),
            notes: dep.notes().to_owned(),
        }
    }
}

impl RolloutValidationItemDto {
    fn from_domain(item: &RolloutValidationItem) -> Self {
        Self {
            id: item.id().to_owned(),
            kind: item.kind().as_str().to_owned(),
            code: item.code().to_owned(),
            label: item.label().to_owned(),
            status: item.status().as_str().to_owned(),
            evidence_note: item.evidence_note().to_owned(),
        }
    }
}

/// Request body for recording a deployment.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct RecordCardDeploymentBody {
    /// `homolog` or `production`.
    pub environment: String,
    /// Version label.
    pub version: String,
    /// Feature flag key.
    pub feature_flag: String,
    /// Rollout percentage.
    pub rollout_percentage: u8,
    /// Optional pipeline URL.
    pub pipeline_url: Option<String>,
    /// Deployment status token.
    pub status: String,
    /// Operator notes.
    pub notes: String,
}

/// Request body for updating validation rows.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct UpdateCardRolloutValidationBody {
    /// Existing row id (omit when adding).
    pub validation_id: Option<String>,
    /// Kind when adding a row.
    pub kind: Option<String>,
    /// Code when adding a row.
    pub code: Option<String>,
    /// Label when adding a row.
    pub label: Option<String>,
    /// New status token.
    pub status: String,
    /// Evidence note.
    pub evidence_note: String,
}

/// Request body for completing a release.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Type)]
pub struct CompleteCardReleaseBody {
    /// Hotfix postmortem summary (optional).
    pub postmortem_summary: Option<String>,
}

/// Rollout mutation response (record only).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardRolloutRecordDto {
    /// Updated rollout aggregate.
    pub record: CardRolloutDto,
}

impl CardRolloutRecordDto {
    /// Maps a saved record without artifact flags.
    #[must_use]
    pub fn from_record(record: CardRolloutRecord) -> Self {
        Self {
            record: CardRolloutDto::from(CardRolloutParts {
                record,
                has_release_markdown: false,
                has_postmortem_markdown: false,
                requires_postmortem: false,
            }),
        }
    }
}

/// Promotion response with updated card.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct PromoteCardToProductionDto {
    /// Updated board card.
    pub card: super::card_dto::CardDto,
    /// Saved rollout record.
    pub rollout: CardRolloutRecordDto,
}

impl PromoteCardToProductionDto {
    /// Builds the response DTO.
    #[must_use]
    pub fn from_parts(card: Card, record: CardRolloutRecord) -> Self {
        Self {
            card: super::card_dto::CardDto::from(card),
            rollout: CardRolloutRecordDto::from_record(record),
        }
    }
}

/// Complete release response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CompleteCardReleaseDto {
    /// Card now in `done` status.
    pub card: super::card_dto::CardDto,
    /// Saved rollout record.
    pub rollout: CardRolloutRecordDto,
}

impl CompleteCardReleaseDto {
    /// Builds the response DTO.
    #[must_use]
    pub fn from_parts(card: Card, record: CardRolloutRecord) -> Self {
        Self {
            card: super::card_dto::CardDto::from(card),
            rollout: CardRolloutRecordDto::from_record(record),
        }
    }
}
