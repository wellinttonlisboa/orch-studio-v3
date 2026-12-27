use application::issue::ports::TrackerAccount;
use application::issue::use_cases::{IssueSourceView, KeyState};
use serde::{Deserialize, Serialize};
use specta::Type;

use super::issue_filters_dto::IssueOptionDto;

/// Type of the card for a type of issue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct IssueCardTypeDto {
    /// Name of the type in the tracker.
    pub kind: String,
    /// Token of the type of the card.
    pub card_type: String,
}

/// Where the issues of a project come from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssueSourceDto {
    /// Address of the tracker.
    pub address: String,
    /// Whether what is sent there is encrypted.
    pub encrypted: bool,
    /// Project of the tracker.
    pub project: Option<IssueOptionDto>,
    /// Types that somebody chose.
    pub card_types: Vec<IssueCardTypeDto>,
    /// `kept`, `missing`, or `address_changed`.
    pub key: String,
    /// The address that the key was given for, when it is another one now.
    pub previous_address: Option<String>,
}

/// Chooses where the issues come from.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct SaveIssueSourceBody {
    /// Address of the tracker. Blank for none.
    pub address: String,
    /// Project of the tracker.
    pub project: Option<IssueOptionDto>,
    /// Types that somebody chose.
    pub card_types: Vec<IssueCardTypeDto>,
}

/// Gives the key of the person.
#[derive(Clone, Deserialize, Type)]
pub struct SaveIssueKeyBody {
    /// The address that the person saw.
    pub address: String,
    /// The key. None to use the one of the address before.
    pub key: Option<String>,
}

/// Whose key it is, and what it opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct TrackerAccountDto {
    /// Name of the person.
    pub person: String,
    /// Projects, by name.
    pub projects: Vec<IssueOptionDto>,
}

impl From<TrackerAccount> for TrackerAccountDto {
    fn from(own: TrackerAccount) -> Self {
        Self { person: own.person, projects: own.projects.into_iter().map(Into::into).collect() }
    }
}

impl From<IssueSourceView> for IssueSourceDto {
    fn from(own: IssueSourceView) -> Self {
        let (key, previous_address) = match own.key {
            KeyState::Kept => ("kept", None),
            KeyState::Missing => ("missing", None),
            KeyState::AddressChanged { from } => ("address_changed", Some(from.to_string())),
        };
        let types = own.source.card_types.into_iter();
        Self {
            encrypted: own.source.address.is_encrypted(),
            address: own.source.address.to_string(),
            project: own.source.project.map(Into::into),
            card_types: types
                .map(|(kind, own)| IssueCardTypeDto { kind, card_type: own.as_str().to_owned() })
                .collect(),
            key: key.to_owned(),
            previous_address,
        }
    }
}
