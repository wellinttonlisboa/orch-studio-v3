//! [`IssueSearch`].

/// Where the issues of a list stand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IssueStateChoice {
    /// Somebody may still work on them.
    #[default]
    Open,
    /// Nobody works on them anymore.
    Closed,
    /// All of them.
    Any,
    /// One of the tracker.
    One(u64),
}

/// Who has the issues of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssuePerson {
    /// Who asks.
    Me,
    /// Nobody.
    Nobody,
    /// One of the tracker.
    One(u64),
}

/// Which issues a person wants to see.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IssueSearch {
    /// Part of the title, or the number.
    pub text: String,
    /// Where they stand.
    pub state: IssueStateChoice,
    /// Who has them. None for anybody.
    pub person: Option<IssuePerson>,
    /// Type.
    pub kind: Option<u64>,
    /// Version.
    pub version: Option<u64>,
    /// Page, from zero.
    pub page: u32,
}

impl IssueStateChoice {
    /// Reads a token: `open`, `closed`, `any`, or an id.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "open" => Some(Self::Open),
            "closed" => Some(Self::Closed),
            "any" => Some(Self::Any),
            id => id.parse().ok().map(Self::One),
        }
    }
}

impl IssuePerson {
    /// Reads a token: `me`, `nobody`, or an id.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "me" => Some(Self::Me),
            "nobody" => Some(Self::Nobody),
            id => id.parse().ok().map(Self::One),
        }
    }
}

impl IssueSearch {
    /// The number of an issue, when that is what was written, as `4190` or `#4190`.
    #[must_use]
    pub fn number(&self) -> Option<u64> {
        let text = self.text.trim();
        text.strip_prefix('#').unwrap_or(text).parse().ok()
    }
}
