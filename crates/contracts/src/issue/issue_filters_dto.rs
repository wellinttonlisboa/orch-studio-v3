use domain::{IssueFilters, IssueOption, TrackedProject};
use serde::{Deserialize, Serialize};
use specta::Type;

/// Something of the tracker with a name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct IssueOptionDto {
    /// Its id there.
    pub id: u32,
    /// Its name there.
    pub name: String,
}

/// What the issues of a project can be narrowed by.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct IssueFiltersDto {
    /// Types.
    pub kinds: Vec<IssueOptionDto>,
    /// Where an issue may stand.
    pub states: Vec<IssueOptionDto>,
    /// Versions still open.
    pub versions: Vec<IssueOptionDto>,
    /// Members. Empty when the person may not see them.
    pub people: Vec<IssueOptionDto>,
}

pub(super) fn small(id: u64) -> u32 {
    u32::try_from(id).unwrap_or(u32::MAX)
}

impl From<IssueOption> for IssueOptionDto {
    fn from(own: IssueOption) -> Self {
        Self { id: small(own.id), name: own.name }
    }
}

impl From<TrackedProject> for IssueOptionDto {
    fn from(own: TrackedProject) -> Self {
        Self { id: small(own.id), name: own.name }
    }
}

impl From<IssueFilters> for IssueFiltersDto {
    fn from(own: IssueFilters) -> Self {
        let all = |own: Vec<IssueOption>| own.into_iter().map(Into::into).collect();
        Self {
            kinds: all(own.kinds),
            states: all(own.states),
            versions: all(own.versions),
            people: all(own.people),
        }
    }
}
