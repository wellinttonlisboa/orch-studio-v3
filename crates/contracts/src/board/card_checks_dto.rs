//! [`CardChecksDto`].

use application::board::use_cases::get_card_checks::GetCardChecksOutput;
use domain::{ChecklistItem, SpecCheckItem, SpecCheckReport};
use serde::{Deserialize, Serialize};
use specta::Type;

/// What the checks of a card found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardChecksDto {
    /// Questions about the requirements. Empty before an agent wrote them.
    pub checklist: Vec<ChecklistItemDto>,
    /// The spec, the plan, and the tasks, compared with each other.
    pub analysis: Option<SpecCheckReportDto>,
    /// The code, compared with the documents.
    pub convergence: Option<SpecCheckReportDto>,
}

/// A question about the text of the requirements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChecklistItemDto {
    /// `CHK001`.
    pub id: String,
    /// The question.
    pub text: String,
    /// Requirement that it is about, or empty.
    pub about: String,
    /// Whether the spec says nothing about it.
    pub gap: bool,
    /// Whether a person said that it is fine.
    pub checked: bool,
}

/// What an agent told.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecCheckReportDto {
    /// In one or two sentences.
    pub summary: String,
    /// Each point.
    pub items: Vec<SpecCheckItemDto>,
    /// Whether the work that it looked at was done again.
    pub outdated: bool,
}

/// A point that was looked at.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SpecCheckItemDto {
    /// `fine`, `gap`, or `conflict`.
    pub level: String,
    /// What it is about.
    pub title: String,
    /// What was found.
    pub text: String,
    /// Stage where it is solved.
    pub solved_in: Option<String>,
}

/// Whether a requirement is fine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct TickChecklistItemBody {
    /// What a person says.
    pub checked: bool,
}

impl From<GetCardChecksOutput> for CardChecksDto {
    fn from(own: GetCardChecksOutput) -> Self {
        Self {
            checklist: own.checklist.into_iter().map(Into::into).collect(),
            analysis: own.checks.analysis.map(Into::into),
            convergence: own.checks.convergence.map(Into::into),
        }
    }
}

impl From<ChecklistItem> for ChecklistItemDto {
    fn from(own: ChecklistItem) -> Self {
        let ChecklistItem { id, text, about, gap, checked } = own;
        Self { id, text, about, gap, checked }
    }
}

impl From<SpecCheckReport> for SpecCheckReportDto {
    fn from(own: SpecCheckReport) -> Self {
        let items = own.items.into_iter().map(Into::into).collect();
        Self { summary: own.summary, items, outdated: own.outdated }
    }
}

impl From<SpecCheckItem> for SpecCheckItemDto {
    fn from(own: SpecCheckItem) -> Self {
        Self {
            level: own.level.as_str().to_owned(),
            title: own.title,
            text: own.text,
            solved_in: own.solved_in.map(|stage| stage.as_str().to_owned()),
        }
    }
}
