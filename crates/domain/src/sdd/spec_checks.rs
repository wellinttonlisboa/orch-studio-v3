//! [`SpecChecks`] the checks of a card.

use super::spec_check_report::SpecCheckReport;

/// Rounds of `converge` that go on without a person. The same limit as the fixes of a review.
const MOST_ROUNDS: u32 = 3;

/// What the last checks of a card found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpecChecks {
    /// Of the documents.
    pub analysis: Option<SpecCheckReport>,
    /// Of the code.
    pub convergence: Option<SpecCheckReport>,
    /// Times that the code was compared since the tasks were written.
    pub rounds: u32,
}

impl SpecChecks {
    /// Keeps what was found in the documents.
    #[must_use]
    pub fn analyzed(self, report: SpecCheckReport) -> Self {
        Self { analysis: Some(report), ..self }
    }

    /// Keeps what was found in the code.
    #[must_use]
    pub fn compared(self, report: SpecCheckReport) -> Self {
        Self { convergence: Some(report), rounds: self.rounds.saturating_add(1), ..self }
    }

    /// The spec or the plan was written again.
    #[must_use]
    pub fn documents_changed(mut self) -> Self {
        if let Some(own) = &mut self.analysis {
            own.outdated = true;
        }
        self
    }

    /// An agent worked on the code again.
    #[must_use]
    pub fn code_changed(mut self) -> Self {
        if let Some(own) = &mut self.convergence {
            own.outdated = true;
        }
        self
    }

    /// Whether the documents were looked at as they are.
    #[must_use]
    pub fn is_analyzed(&self) -> bool {
        self.analysis.as_ref().is_some_and(|own| !own.outdated)
    }

    /// Whether the code was compared as it is.
    #[must_use]
    pub fn is_compared(&self) -> bool {
        self.convergence.as_ref().is_some_and(|own| !own.outdated)
    }

    /// Whether another round goes on by itself.
    #[must_use]
    pub const fn can_compare_again(&self) -> bool {
        self.rounds < MOST_ROUNDS
    }
}
