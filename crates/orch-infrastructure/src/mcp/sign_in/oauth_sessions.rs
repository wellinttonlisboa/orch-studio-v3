//! [`OAuthMcpSessions`].

use std::collections::BTreeMap;
use std::sync::Arc;

use async_trait::async_trait;
use orch_application::mcp::ports::McpSessions;
use orch_application::shared::ports::{Clock, PortError, domain_unix_ms};
use orch_application::vault::ports::SecretStorePort;
use orch_domain::McpSignInSession;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Mutex;

use super::authorization_server::AuthorizationServer;
use super::client_identity::ClientIdentity;
use super::oauth_http::{OAuthHttp, OAuthReply};
use super::secret_blob;
use super::session_records::{SessionRecord, SessionRecords};
use crate::shared::database::Database;

const SESSION: &str = "MCP_SESSION";

/// An agent keeps the token it started with, so one that ends sooner is renewed first.
const RENEW_BEFORE_MS: i64 = 30 * 60 * 1000;

/// Everything secret about a session, kept as one vault entry.
#[derive(Clone, Serialize, Deserialize)]
struct SessionSecrets {
    access: String,
    refresh: Option<String>,
    client: ClientIdentity,
}

/// Sessions Orch opened itself: tokens in the vault, the rest in a file.
pub struct OAuthMcpSessions {
    http: Arc<OAuthHttp>,
    store: Arc<dyn SecretStorePort>,
    clock: Arc<dyn Clock>,
    records: SessionRecords,
    /// A refresh token works once, so two runs must not renew at the same time.
    renewing: Mutex<()>,
}

impl OAuthMcpSessions {
    /// Creates the adapter.
    pub fn new(
        database: Database,
        store: Arc<dyn SecretStorePort>,
        clock: Arc<dyn Clock>,
    ) -> Result<Self, PortError> {
        Ok(Self {
            http: Arc::new(OAuthHttp::new()?),
            store,
            clock,
            records: SessionRecords::new(database),
            renewing: Mutex::new(()),
        })
    }

    pub(super) fn http(&self) -> Arc<OAuthHttp> {
        Arc::clone(&self.http)
    }

    pub(super) fn store(&self) -> Arc<dyn SecretStorePort> {
        Arc::clone(&self.store)
    }

    /// Records a person who just signed in.
    pub(super) async fn open(
        &self,
        address: &str,
        server: &AuthorizationServer,
        client: ClientIdentity,
        reply: &OAuthReply,
    ) -> Result<(), PortError> {
        let record = SessionRecord {
            issuer: server.issuer.clone(),
            token_endpoint: server.token_endpoint.clone(),
            revocation_endpoint: server.revocation_endpoint.clone(),
            signed_in_at_unix_ms: domain_unix_ms(self.clock.as_ref())?,
            expires_at_unix_ms: None,
            renews: false,
        };
        self.keep(address, record, client, None, reply).await.map(drop)
    }

    /// Keeps the tokens of `reply`; a service that renews without a new refresh token means the
    /// old one goes on working.
    async fn keep(
        &self,
        address: &str,
        mut record: SessionRecord,
        client: ClientIdentity,
        old_refresh: Option<String>,
        reply: &OAuthReply,
    ) -> Result<String, PortError> {
        let access = reply
            .text("access_token")
            .ok_or_else(|| PortError::Repository("access_token".to_owned()))?;
        let refresh = reply.text("refresh_token").or(old_refresh);
        let now = domain_unix_ms(self.clock.as_ref())?;
        record.expires_at_unix_ms = reply
            .body
            .get("expires_in")
            .and_then(Value::as_i64)
            .map(|seconds| now.saturating_add(seconds.saturating_mul(1000)));
        record.renews = refresh.is_some();
        let secrets = SessionSecrets { access: access.clone(), refresh, client };
        let place = secret_blob::place(SESSION, address)?;
        secret_blob::save(self.store.as_ref(), &place, &secrets).await?;
        self.records.set(address, Some(record)).await?;
        Ok(access)
    }

    async fn renewed(
        &self,
        address: &str,
        record: SessionRecord,
        secrets: &SessionSecrets,
    ) -> Result<Option<String>, PortError> {
        let Some(refresh) = secrets.refresh.clone() else { return Ok(None) };
        let mut form = BTreeMap::from([
            ("grant_type", "refresh_token".to_owned()),
            ("refresh_token", refresh.clone()),
            ("resource", address.to_owned()),
        ]);
        let basic = secrets.client.identify(&mut form);
        match self.http.send_form(&record.token_endpoint, basic, &form).await {
            Ok(reply) if reply.ok() && reply.text("access_token").is_some() => {
                let client = secrets.client.clone();
                self.keep(address, record, client, Some(refresh), &reply).await.map(Some)
            }
            _ => Ok(None),
        }
    }
}

#[async_trait]
impl McpSessions for OAuthMcpSessions {
    async fn session(&self, address: &str) -> Result<Option<McpSignInSession>, PortError> {
        Ok(self.records.find(address).await?.map(|record| McpSignInSession {
            issuer: record.issuer,
            signed_in_at_unix_ms: record.signed_in_at_unix_ms,
            expires_at_unix_ms: record.expires_at_unix_ms,
            renews: record.renews,
        }))
    }

    async fn access_token(&self, address: &str) -> Result<Option<String>, PortError> {
        let _renewing = self.renewing.lock().await;
        let place = secret_blob::place(SESSION, address)?;
        let Some(record) = self.records.find(address).await? else { return Ok(None) };
        let secrets: Option<SessionSecrets> =
            secret_blob::load(self.store.as_ref(), &place).await?;
        let Some(secrets) = secrets else { return Ok(None) };
        let now = domain_unix_ms(self.clock.as_ref())?;
        let left = record.expires_at_unix_ms.map_or(i64::MAX, |end| end.saturating_sub(now));
        if left > RENEW_BEFORE_MS {
            return Ok(Some(secrets.access));
        }
        let renewed = self.renewed(address, record, &secrets).await?;
        Ok(renewed.or_else(|| (left > 0).then_some(secrets.access)))
    }

    async fn sign_out(&self, address: &str) -> Result<(), PortError> {
        let _renewing = self.renewing.lock().await;
        let place = secret_blob::place(SESSION, address)?;
        let secrets: Option<SessionSecrets> =
            secret_blob::load(self.store.as_ref(), &place).await?;
        let endpoint =
            self.records.find(address).await?.and_then(|record| record.revocation_endpoint);
        if let (Some(secrets), Some(endpoint)) = (secrets, endpoint) {
            let tokens = [
                ("refresh_token", secrets.refresh.clone()),
                ("access_token", Some(secrets.access.clone())),
            ];
            for (kind, token) in tokens {
                let Some(token) = token else { continue };
                let mut form =
                    BTreeMap::from([("token", token), ("token_type_hint", kind.to_owned())]);
                let basic = secrets.client.identify(&mut form);
                // The person signs out here even when the service does not answer.
                let _ = self.http.send_form(&endpoint, basic, &form).await;
            }
        }
        self.store.delete(&place).await?;
        self.records.set(address, None).await
    }
}
