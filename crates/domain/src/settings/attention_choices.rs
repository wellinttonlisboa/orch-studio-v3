//! [`AttentionChoices`].

/// Notices that a project wants or does not want. What is missing follows the general ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AttentionChoices {
    /// A card or a conversation needs the person.
    pub needs_you: Option<bool>,
    /// A check failed.
    pub gate_failure: Option<bool>,
    /// An automation failed.
    pub automation_failure: Option<bool>,
}
