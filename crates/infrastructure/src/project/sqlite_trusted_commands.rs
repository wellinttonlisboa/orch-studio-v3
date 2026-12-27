//! [`SqliteTrustedCommands`].

use application::project::ports::TrustedCommands;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::ProjectId;
use sha2::{Digest, Sha256};

use crate::shared::database::Database;

/// Keeps a hash of each command, on this computer only.
pub struct SqliteTrustedCommands {
    database: Database,
}

impl SqliteTrustedCommands {
    /// Uses the database of the app.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn hash(command: &str) -> Vec<u8> {
    Sha256::digest(command).to_vec()
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("trusted commands: {error}"))
}

#[async_trait]
impl TrustedCommands for SqliteTrustedCommands {
    async fn trust(&self, project_id: &ProjectId, command: &str) -> Result<(), PortError> {
        let (project, hash) = (project_id.as_str().to_owned(), hash(command));
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT OR IGNORE INTO trusted_commands (project_id, hash) VALUES (?1, ?2)",
                    rusqlite::params![project, hash],
                )
                .map(|_| ())
                .map_err(|e| failed(&e))
            })
            .await
    }

    async fn are_trusted(
        &self,
        project_id: &ProjectId,
        commands: &[String],
    ) -> Result<Vec<bool>, PortError> {
        if commands.is_empty() {
            return Ok(Vec::new());
        }
        let project = project_id.as_str().to_owned();
        let hashes: Vec<_> = commands.iter().map(|own| hash(own)).collect();
        self.database
            .run(move |conn| {
                let sql = "SELECT 1 FROM trusted_commands WHERE project_id = ?1 AND hash = ?2";
                let mut find = conn.prepare(sql).map_err(|e| failed(&e))?;
                let is = |hash: Vec<u8>| find.exists(rusqlite::params![project, hash]);
                hashes.into_iter().map(is).collect::<Result<_, _>>().map_err(|e| failed(&e))
            })
            .await
    }
}
