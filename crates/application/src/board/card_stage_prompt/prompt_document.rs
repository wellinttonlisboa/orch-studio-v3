//! [`PromptDocument`].

/// A document the agent receives whole.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptDocument {
    /// Its name in the folder of the card.
    pub name: String,
    /// Its text.
    pub text: String,
}
