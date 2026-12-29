//! Persistence schema for [`SpecChecks`].

use domain::{CardStage, SpecCheckItem, SpecCheckLevel, SpecCheckReport, SpecChecks};
use serde::{Deserialize, Serialize};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct StoredSpecChecks {
    #[serde(skip_serializing_if = "Option::is_none")]
    analysis: Option<StoredReport>,
    #[serde(skip_serializing_if = "Option::is_none")]
    convergence: Option<StoredReport>,
    rounds: u32,
}

#[derive(Serialize, Deserialize)]
struct StoredReport {
    summary: String,
    items: Vec<StoredItem>,
    #[serde(default)]
    outdated: bool,
}

#[derive(Serialize, Deserialize)]
struct StoredItem {
    level: String,
    title: String,
    text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    solved_in: Option<String>,
}

impl From<&SpecCheckReport> for StoredReport {
    fn from(own: &SpecCheckReport) -> Self {
        let items = own.items.iter().map(|item| StoredItem {
            level: item.level.as_str().to_owned(),
            title: item.title.clone(),
            text: item.text.clone(),
            solved_in: item.solved_in.map(|stage| stage.as_str().to_owned()),
        });
        Self { summary: own.summary.clone(), items: items.collect(), outdated: own.outdated }
    }
}

impl From<StoredReport> for SpecCheckReport {
    fn from(own: StoredReport) -> Self {
        let items = own.items.into_iter().map(|item| SpecCheckItem {
            // One that a newer version wrote still deserves a look.
            level: SpecCheckLevel::from_str_token(&item.level).unwrap_or(SpecCheckLevel::Gap),
            title: item.title,
            text: item.text,
            solved_in: item.solved_in.as_deref().and_then(CardStage::from_str_token),
        });
        Self { summary: own.summary, items: items.collect(), outdated: own.outdated }
    }
}

impl From<&SpecChecks> for StoredSpecChecks {
    fn from(own: &SpecChecks) -> Self {
        Self {
            analysis: own.analysis.as_ref().map(Into::into),
            convergence: own.convergence.as_ref().map(Into::into),
            rounds: own.rounds,
        }
    }
}

impl From<StoredSpecChecks> for SpecChecks {
    fn from(own: StoredSpecChecks) -> Self {
        Self {
            analysis: own.analysis.map(Into::into),
            convergence: own.convergence.map(Into::into),
            rounds: own.rounds,
        }
    }
}
