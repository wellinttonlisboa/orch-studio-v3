//! [`McpSignInProgress`].

use super::mcp_sign_in_state::McpSignInState;

/// A sign-in under way in the person's browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpSignInProgress {
    /// Where it stands.
    pub state: McpSignInState,
    /// Page to open.
    pub link: String,
    /// Address the browser comes back to.
    pub redirect: String,
}
