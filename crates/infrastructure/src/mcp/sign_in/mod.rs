//! Code Studio's own sign-in to remote servers: the MCP authorization specification (OAuth 2.1 with
//! PKCE), in which Code Studio is the client and the browser comes back to this machine.

mod authorization_server;
mod browser_sign_in;
#[cfg(test)]
mod browser_sign_in_test;
mod client_identity;
mod client_registry;
mod oauth_http;
mod oauth_sessions;
mod return_address;
mod return_page;
mod secret_blob;
mod session_records;

pub use browser_sign_in::BrowserMcpSignIn;
pub use oauth_sessions::OAuthMcpSessions;
