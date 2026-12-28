//! [`MemoryChoices`].

use super::{LearnMode, SubjectReader};
use crate::AgentKindSlug;

/// What a person chose about the memory. What is missing follows the next level.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MemoryChoices {
    /// Whether agents are reminded of what is known when they begin.
    pub remember: Option<bool>,
    /// What happens to what they learn.
    pub learn: Option<LearnMode>,
    /// Who finds what is about the same subject.
    pub subjects: Option<SubjectReader>,
    /// Which CLI, when it is one. It belongs to the choice above.
    pub subjects_cli: Option<AgentKindSlug>,
}

impl MemoryChoices {
    /// These, with what is missing taken from the ones below.
    #[must_use]
    pub fn over(self, below: Self) -> Self {
        let chose = self.subjects.is_some();
        Self {
            remember: self.remember.or(below.remember),
            learn: self.learn.or(below.learn),
            subjects: self.subjects.or(below.subjects),
            subjects_cli: if chose { self.subjects_cli } else { below.subjects_cli },
        }
    }

    /// Without a choice, no text goes anywhere and nothing is downloaded.
    #[must_use]
    pub fn reads_subjects(&self) -> SubjectReader {
        self.subjects.unwrap_or_default()
    }

    /// Without a choice, a person decides about each thing.
    #[must_use]
    pub fn learns(&self) -> LearnMode {
        self.learn.unwrap_or_default()
    }

    /// Nobody has to turn it on.
    #[must_use]
    pub fn remembers(&self) -> bool {
        self.remember.unwrap_or(true)
    }
}
