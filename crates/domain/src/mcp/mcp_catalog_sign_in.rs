//! [`McpCatalogSignIn`].

/// How a recommended server signs people in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum McpCatalogSignIn {
    /// It does not.
    None,
    /// In the browser.
    Browser,
    /// In the browser, through an app the person registers with the service.
    RegisteredApp {
        /// Page where the app is registered.
        setup_url: String,
    },
}
