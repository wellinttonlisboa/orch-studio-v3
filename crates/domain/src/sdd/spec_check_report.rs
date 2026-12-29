//! [`SpecCheckReport`] what an agent found in a check.

use crate::board::CardStage;

/// How a point of a check is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpecCheckLevel {
    /// As it should be.
    Fine,
    /// Missing or weak.
    Gap,
    /// Documents that contradict each other, or the constitution.
    Conflict,
}

impl SpecCheckLevel {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fine => "fine",
            Self::Gap => "gap",
            Self::Conflict => "conflict",
        }
    }

    /// Parses a stable API token.
    #[must_use]
    pub fn from_str_token(raw: &str) -> Option<Self> {
        [Self::Fine, Self::Gap, Self::Conflict].into_iter().find(|own| own.as_str() == raw)
    }
}

/// A point that was looked at.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecCheckItem {
    /// How it is.
    pub level: SpecCheckLevel,
    /// What it is about, in one line.
    pub title: String,
    /// What was found.
    pub text: String,
    /// Stage where it is solved.
    pub solved_in: Option<CardStage>,
}

/// What an agent told. The documents may have changed since.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecCheckReport {
    /// In one or two sentences.
    pub summary: String,
    /// Each point.
    pub items: Vec<SpecCheckItem>,
    /// Whether the work that it looked at was done again.
    pub outdated: bool,
}
