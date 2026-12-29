//! [`StoredMergeWork`].

use std::collections::BTreeMap;

use domain::{MergeAnswer, MergeChoice, MergeProposal, MergeSide, MergeWork};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredAnswer {
    Project,
    Conversation,
    Both,
    Text(String),
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum StoredChoice {
    Own(StoredAnswer),
    Proposed,
}

#[derive(Serialize, Deserialize)]
struct StoredProposal {
    answer: StoredAnswer,
    why: String,
}

/// What was decided about a copy, as it is in its file.
#[derive(Serialize, Deserialize)]
pub(super) struct StoredMergeWork {
    asked: Vec<String>,
    proposals: BTreeMap<String, StoredProposal>,
    choices: BTreeMap<String, StoredChoice>,
}

impl From<&MergeAnswer> for StoredAnswer {
    fn from(value: &MergeAnswer) -> Self {
        match value {
            MergeAnswer::Side(MergeSide::Project) => Self::Project,
            MergeAnswer::Side(MergeSide::Conversation) => Self::Conversation,
            MergeAnswer::Both => Self::Both,
            MergeAnswer::Text(text) => Self::Text(text.clone()),
        }
    }
}

impl From<StoredAnswer> for MergeAnswer {
    fn from(value: StoredAnswer) -> Self {
        match value {
            StoredAnswer::Project => Self::Side(MergeSide::Project),
            StoredAnswer::Conversation => Self::Side(MergeSide::Conversation),
            StoredAnswer::Both => Self::Both,
            StoredAnswer::Text(text) => Self::Text(text),
        }
    }
}

impl From<&MergeWork> for StoredMergeWork {
    fn from(value: &MergeWork) -> Self {
        let proposals = value.proposals.iter().map(|(id, own)| {
            let stored = StoredProposal { answer: (&own.answer).into(), why: own.why.clone() };
            (id.clone(), stored)
        });
        let choices = value.choices.iter().map(|(id, own)| {
            let stored = match own {
                MergeChoice::Own(answer) => StoredChoice::Own(answer.into()),
                MergeChoice::Proposed => StoredChoice::Proposed,
            };
            (id.clone(), stored)
        });
        Self {
            asked: value.asked.clone(),
            proposals: proposals.collect(),
            choices: choices.collect(),
        }
    }
}

impl From<StoredMergeWork> for MergeWork {
    fn from(value: StoredMergeWork) -> Self {
        let proposals = value
            .proposals
            .into_iter()
            .map(|(id, own)| (id, MergeProposal { answer: own.answer.into(), why: own.why }));
        let choices = value.choices.into_iter().map(|(id, own)| {
            let choice = match own {
                StoredChoice::Own(answer) => MergeChoice::Own(answer.into()),
                StoredChoice::Proposed => MergeChoice::Proposed,
            };
            (id, choice)
        });
        Self { asked: value.asked, proposals: proposals.collect(), choices: choices.collect() }
    }
}
