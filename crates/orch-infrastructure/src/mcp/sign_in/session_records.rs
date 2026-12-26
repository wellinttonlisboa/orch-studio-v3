//! [`SessionRecords`].

use orch_application::shared::ports::PortError;
use serde::{Deserialize, Serialize};

use crate::shared::database::{Database, Records};

/// What is not secret about a session.
#[derive(Clone, Serialize, Deserialize)]
pub struct SessionRecord {
    pub issuer: String,
    pub token_endpoint: String,
    pub revocation_endpoint: Option<String>,
    pub signed_in_at_unix_ms: i64,
    pub expires_at_unix_ms: Option<i64>,
    pub renews: bool,
}

/// Sessions by server address, on this machine.
pub struct SessionRecords {
    sessions: Records<SessionRecord>,
}

impl SessionRecords {
    pub const fn new(database: Database) -> Self {
        Self { sessions: Records::new(database, "mcp_session") }
    }

    pub async fn find(&self, address: &str) -> Result<Option<SessionRecord>, PortError> {
        self.sessions.find("", address).await
    }

    /// `None` removes the record.
    pub async fn set(&self, address: &str, record: Option<SessionRecord>) -> Result<(), PortError> {
        match record {
            Some(record) => self.sessions.save("", address, &record).await,
            None => self.sessions.delete("", address).await.map(drop),
        }
    }
}
