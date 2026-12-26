//! [`ClientRegistry`].

use std::sync::Arc;

use orch_application::mcp::ports::McpSignInApp;
use orch_application::shared::ports::PortError;
use orch_application::vault::ports::SecretStorePort;
use serde_json::json;

use super::authorization_server::AuthorizationServer;
use super::client_identity::ClientIdentity;
use super::oauth_http::OAuthHttp;
use super::secret_blob;

/// Name shown on the consent page of the service.
const CLIENT_NAME: &str = "Orch Studio";

const APP: &str = "MCP_APP";
const REGISTRATION: &str = "MCP_CLIENT";

/// Finds or creates the identity of Orch at each service.
pub struct ClientRegistry {
    http: Arc<OAuthHttp>,
    store: Arc<dyn SecretStorePort>,
}

impl ClientRegistry {
    pub fn new(http: Arc<OAuthHttp>, store: Arc<dyn SecretStorePort>) -> Self {
        Self { http, store }
    }

    /// In this order: the app typed now, the app typed before, the registration made before, and
    /// a new registration (RFC 7591).
    pub async fn identity(
        &self,
        address: &str,
        server: &AuthorizationServer,
        redirect: &str,
        app: Option<McpSignInApp>,
    ) -> Result<ClientIdentity, PortError> {
        let app_place = secret_blob::place(APP, address)?;
        if let Some(app) = app {
            let supports = |method: &str| server.client_methods.iter().any(|own| own == method);
            let identity = ClientIdentity {
                id: app.client_id,
                secret: app.client_secret,
                basic: supports("client_secret_basic") && !supports("client_secret_post"),
            };
            secret_blob::save(self.store.as_ref(), &app_place, &identity).await?;
            return Ok(identity);
        }
        if let Some(identity) = secret_blob::load(self.store.as_ref(), &app_place).await? {
            return Ok(identity);
        }
        let place = secret_blob::place(REGISTRATION, &format!("{} {redirect}", server.issuer))?;
        if let Some(identity) = secret_blob::load(self.store.as_ref(), &place).await? {
            return Ok(identity);
        }
        let identity = self.register(server, redirect).await?;
        secret_blob::save(self.store.as_ref(), &place, &identity).await?;
        Ok(identity)
    }

    /// Forgets identities the service no longer accepts, so that the next sign-in starts clean.
    pub async fn forget(
        &self,
        address: &str,
        server: &AuthorizationServer,
        redirect: &str,
    ) -> Result<(), PortError> {
        self.store.delete(&secret_blob::place(APP, address)?).await?;
        let subject = format!("{} {redirect}", server.issuer);
        self.store.delete(&secret_blob::place(REGISTRATION, &subject)?).await
    }

    async fn register(
        &self,
        server: &AuthorizationServer,
        redirect: &str,
    ) -> Result<ClientIdentity, PortError> {
        // The person registers the app with this return address.
        let needs_app =
            || PortError::Refused { code: "mcp.app_required", subject: redirect.to_owned() };
        let endpoint = server.registration_endpoint.as_ref().ok_or_else(needs_app)?;
        let request = json!({
            "client_name": CLIENT_NAME,
            "redirect_uris": [redirect],
            "grant_types": ["authorization_code", "refresh_token"],
            "response_types": ["code"],
            "token_endpoint_auth_method": "none",
        });
        let reply = self.http.send_json(endpoint, &request).await?;
        let id = reply.text("client_id").filter(|_| reply.ok()).ok_or_else(needs_app)?;
        Ok(ClientIdentity {
            id,
            secret: reply.text("client_secret"),
            basic: reply.text("token_endpoint_auth_method").as_deref()
                == Some("client_secret_basic"),
        })
    }
}
