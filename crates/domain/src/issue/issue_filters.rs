//! [`IssueFilters`].

/// Something of the tracker that a list can be narrowed by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssueOption {
    /// Its id there.
    pub id: u64,
    /// Its name there.
    pub name: String,
}

/// What the issues of a project can be narrowed by. A part that the person may not read is empty.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IssueFilters {
    /// Types.
    pub kinds: Vec<IssueOption>,
    /// Where an issue may stand.
    pub states: Vec<IssueOption>,
    /// Versions still open.
    pub versions: Vec<IssueOption>,
    /// Members.
    pub people: Vec<IssueOption>,
}
