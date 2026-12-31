//! [`SqliteInitiativeRepository`].

use application::initiative::ports::InitiativeRepository;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{Initiative, InitiativeId};
use rusqlite::{OptionalExtension, params};

use super::stored_initiative::{StoredInitiative, from_domain, to_domain};
use crate::shared::database::Database;

/// Initiatives recorded by the app.
pub struct SqliteInitiativeRepository {
    database: Database,
}

impl SqliteInitiativeRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn decode(payload: &str) -> Result<Initiative, PortError> {
    let stored: StoredInitiative = serde_json::from_str(payload)
        .map_err(|e| PortError::unreadable("initiative.unreadable", e))?;
    to_domain(stored)
}

#[async_trait]
impl InitiativeRepository for SqliteInitiativeRepository {
    async fn list(&self) -> Result<Vec<Initiative>, PortError> {
        self.database
            .run(|conn| {
                let mut statement = conn
                    .prepare("SELECT payload FROM initiatives ORDER BY sequence DESC")
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let rows = statement
                    .query_map([], |row| row.get::<_, String>(0))
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                let mut items = Vec::new();
                for row in rows {
                    items.push(decode(&row.map_err(|e| PortError::Repository(e.to_string()))?)?);
                }
                Ok(items)
            })
            .await
    }

    async fn find(&self, id: &InitiativeId) -> Result<Option<Initiative>, PortError> {
        let id = id.as_str().to_owned();
        self.database
            .run(move |conn| {
                let found = conn
                    .query_row(
                        "SELECT payload FROM initiatives WHERE id = ?1",
                        params![id],
                        |row| row.get::<_, String>(0),
                    )
                    .optional()
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                found.map(|payload| decode(&payload)).transpose()
            })
            .await
    }

    async fn next_sequence(&self) -> Result<u64, PortError> {
        self.database
            .run(|conn| {
                let current: i64 = conn
                    .query_row("SELECT COALESCE(MAX(sequence), 0) FROM initiatives", [], |row| {
                        row.get(0)
                    })
                    .map_err(|e| PortError::Repository(e.to_string()))?;
                Ok(u64::try_from(current).unwrap_or(0) + 1)
            })
            .await
    }

    async fn save(&self, initiative: &Initiative) -> Result<(), PortError> {
        let id = initiative.id().as_str().to_owned();
        let sequence = i64::try_from(initiative.id().sequence()).unwrap_or(i64::MAX);
        let payload = serde_json::to_string(&from_domain(initiative))
            .map_err(|e| PortError::Repository(e.to_string()))?;
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO initiatives (id, sequence, payload) VALUES (?1, ?2, ?3)",
                    params![id, sequence, payload],
                )
                .map_err(|e| PortError::Repository(e.to_string()))?;
                Ok(())
            })
            .await
    }
}
