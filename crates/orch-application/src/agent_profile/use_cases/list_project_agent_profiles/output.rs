//! [`ListProjectAgentProfilesOutput`].

use orch_domain::EffectiveAgentProfile;

/// `ListProjectAgentProfilesOutput`.
pub struct ListProjectAgentProfilesOutput {
    /// `items` field.
    pub items: Vec<EffectiveAgentProfile>,
}
