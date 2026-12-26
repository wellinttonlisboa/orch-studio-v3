//! [`StageAgentInput`].

/// Pick of one stage, as tokens.
#[derive(Debug, Clone)]
pub struct StageAgentInput {
    /// Stage token.
    pub stage: String,
    /// Agent profile, when picked.
    pub profile_slug: Option<String>,
    /// CLI, when picked.
    pub provider_slug: Option<String>,
}
