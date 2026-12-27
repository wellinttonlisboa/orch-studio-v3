//! [`MemoryChoices`].

use super::LearnMode;

/// What a person chose about the memory. What is missing follows the next level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryChoices {
    /// Whether agents are reminded of what is known when they begin.
    pub remember: Option<bool>,
    /// What happens to what they learn.
    pub learn: Option<LearnMode>,
}

impl MemoryChoices {
    /// These, with what is missing taken from the ones below.
    #[must_use]
    pub const fn over(self, below: Self) -> Self {
        Self {
            remember: if self.remember.is_some() { self.remember } else { below.remember },
            learn: if self.learn.is_some() { self.learn } else { below.learn },
        }
    }

    /// Without a choice, a person decides about each thing.
    #[must_use]
    pub fn learns(self) -> LearnMode {
        self.learn.unwrap_or_default()
    }

    /// Nobody has to turn it on.
    #[must_use]
    pub fn remembers(self) -> bool {
        self.remember.unwrap_or(true)
    }
}
