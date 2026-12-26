//! [`McpSignInRequest`].

/// Starts a sign-in to a remote server.
#[derive(Clone)]
pub struct McpSignInRequest {
    /// Address of the server.
    pub address: String,
    /// App the person registered with the service, when it asks for one.
    pub app: Option<McpSignInApp>,
    /// Words of the page the browser ends on.
    pub words: McpSignInWords,
}

/// App registered with a service.
#[derive(Clone)]
pub struct McpSignInApp {
    /// Public id.
    pub client_id: String,
    /// Secret, when the service gave one.
    pub client_secret: Option<String>,
}

/// Texts of the last page, already in the person's language.
#[derive(Debug, Clone, Default)]
pub struct McpSignInWords {
    /// Title when it worked.
    pub done_title: String,
    /// Text when it worked.
    pub done_text: String,
    /// Title when it did not.
    pub failed_title: String,
    /// Text when it did not.
    pub failed_text: String,
}
