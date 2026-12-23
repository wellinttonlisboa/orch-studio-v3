//! [`AgentQuestionChoice`] optional multiple-choice entry.

use super::error::FlowError;

/// One selectable answer option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentQuestionChoice {
    id: String,
    label: String,
}

impl AgentQuestionChoice {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Result<Self, FlowError> {
        let id = id.into();
        if id.trim().is_empty() {
            return Err(FlowError::InvalidAgentQuestionChoice(id));
        }
        Ok(Self { id, label: label.into() })
    }

    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
}
