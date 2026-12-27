//! [`MemoryChoices`].

/// What a person chose about the memory. What is missing follows the next level.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemoryChoices {
    /// Whether agents are reminded of what is known when they begin.
    pub remember: Option<bool>,
}

impl MemoryChoices {
    /// These, with what is missing taken from the ones below.
    #[must_use]
    pub const fn over(self, below: Self) -> Self {
        Self { remember: if self.remember.is_some() { self.remember } else { below.remember } }
    }

    /// Nobody has to turn it on.
    #[must_use]
    pub fn remembers(self) -> bool {
        self.remember.unwrap_or(true)
    }
}
