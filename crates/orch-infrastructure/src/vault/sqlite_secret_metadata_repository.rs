//! SQLite [`SecretMetadataRepository`].

use async_trait::async_trait;
use orch_application::shared::ports::PortError;
use orch_application::vault::ports::SecretMetadataRepository;
use orch_domain::{AgentProfileSlug, SecretKey, SecretMetadata, SecretScope, SecretVaultError};
use rusqlite::{Row, params};

use crate::shared::database::Database;

/// SQLite metadata for vault secrets.
pub struct SqliteSecretMetadataRepository {
    database: Database,
}

impl SqliteSecretMetadataRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn encode_scope(scope: &SecretScope) -> (String, String) {
    match scope {
        SecretScope::Global => ("global".to_owned(), String::new()),
        SecretScope::Project(id) => ("project".to_owned(), id.as_str().to_owned()),
    }
}

fn decode_scope(kind: &str, project_id: String) -> Result<SecretScope, PortError> {
    match kind {
        "global" => Ok(SecretScope::Global),
        "project" => {
            if project_id.is_empty() {
                return Err(PortError::Repository("project scope row missing project_id".into()));
            }
            Ok(SecretScope::Project(
                orch_domain::ProjectId::new(project_id)
                    .map_err(|e| PortError::Repository(e.to_string()))?,
            ))
        }
        other => Err(PortError::Repository(format!("unknown scope kind: {other}"))),
    }
}

fn encode_slugs(slugs: &[AgentProfileSlug]) -> Result<String, PortError> {
    let tokens: Vec<&str> = slugs.iter().map(AgentProfileSlug::as_str).collect();
    serde_json::to_string(&tokens).map_err(|e| PortError::Repository(format!("encode slugs: {e}")))
}

fn decode_slugs(raw: &str) -> Result<Vec<AgentProfileSlug>, PortError> {
    let tokens: Vec<String> = serde_json::from_str(raw)
        .map_err(|e| PortError::Repository(format!("decode slugs: {e}")))?;
    let mut out = Vec::with_capacity(tokens.len());
    for token in tokens {
        out.push(AgentProfileSlug::new(token).map_err(|e| PortError::Repository(e.to_string()))?);
    }
    Ok(out)
}

fn row_get<T: rusqlite::types::FromSql>(row: &Row<'_>, idx: usize) -> Result<T, PortError> {
    row.get(idx).map_err(|e| PortError::Repository(format!("row col {idx}: {e}")))
}

fn row_to_metadata(row: &Row<'_>) -> Result<SecretMetadata, PortError> {
    let scope = decode_scope(&row_get::<String>(row, 0)?, row_get::<String>(row, 1)?)?;
    let key = SecretKey::new(row_get::<String>(row, 2)?)
        .map_err(|e: SecretVaultError| PortError::Repository(e.to_string()))?;
    let allowed = decode_slugs(&row_get::<String>(row, 5)?)?;
    let label: String = row_get(row, 3)?;
    let description: Option<String> = row_get(row, 4)?;
    let created_at: i64 = row_get(row, 6)?;
    let updated_at: i64 = row_get(row, 7)?;
    let mut metadata = SecretMetadata::new(
        scope,
        key,
        label.clone(),
        description.clone(),
        allowed.clone(),
        created_at,
    );
    metadata.update_details(label, description, allowed, updated_at);
    Ok(metadata)
}

const SELECT_COLS: &str =
    "scope_kind, project_id, secret_key, label, description, allowed_slugs_json,
    created_at_unix_ms, updated_at_unix_ms";

#[async_trait]
impl SecretMetadataRepository for SqliteSecretMetadataRepository {
    async fn list(&self, scope: &SecretScope) -> Result<Vec<SecretMetadata>, PortError> {
        let database = self.database.clone();
        let (kind, project_id) = encode_scope(scope);
        tokio::task::spawn_blocking(move || list_blocking(&database, kind, project_id))
            .await
            .map_err(|e| PortError::Repository(format!("join list vault metadata: {e}")))?
    }

    async fn find(
        &self,
        scope: &SecretScope,
        key: &SecretKey,
    ) -> Result<Option<SecretMetadata>, PortError> {
        let database = self.database.clone();
        let (kind, project_id) = encode_scope(scope);
        let key_token = key.as_str().to_owned();
        tokio::task::spawn_blocking(move || find_blocking(&database, kind, project_id, key_token))
            .await
            .map_err(|e| PortError::Repository(format!("join find vault metadata: {e}")))?
    }

    async fn save(&self, metadata: &SecretMetadata) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = metadata.clone();
        tokio::task::spawn_blocking(move || save_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join save vault metadata: {e}")))?
    }

    async fn delete(&self, scope: &SecretScope, key: &SecretKey) -> Result<(), PortError> {
        let database = self.database.clone();
        let (kind, project_id) = encode_scope(scope);
        let key_token = key.as_str().to_owned();
        tokio::task::spawn_blocking(move || delete_blocking(&database, kind, project_id, key_token))
            .await
            .map_err(|e| PortError::Repository(format!("join delete vault metadata: {e}")))?
    }

    async fn count_for_project(
        &self,
        project_id: &orch_domain::ProjectId,
    ) -> Result<u32, PortError> {
        let database = self.database.clone();
        let pid = project_id.as_str().to_owned();
        tokio::task::spawn_blocking(move || count_project_blocking(&database, pid))
            .await
            .map_err(|e| PortError::Repository(format!("join count project secrets: {e}")))?
    }

    async fn count_global(&self) -> Result<u32, PortError> {
        let database = self.database.clone();
        tokio::task::spawn_blocking(move || count_global_blocking(&database))
            .await
            .map_err(|e| PortError::Repository(format!("join count global secrets: {e}")))?
    }

    async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError> {
        let database = self.database.clone();
        tokio::task::spawn_blocking(move || list_every_blocking(&database))
            .await
            .map_err(|e| PortError::Repository(format!("join list all vault metadata: {e}")))?
    }
}

fn list_every_blocking(database: &Database) -> Result<Vec<SecretMetadata>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {SELECT_COLS} FROM vault_secret_metadata ORDER BY scope_kind, project_id, secret_key"
        ))
        .map_err(|e| PortError::Repository(format!("prepare list every: {e}")))?;
    let mut rows =
        stmt.query([]).map_err(|e| PortError::Repository(format!("query list every: {e}")))?;
    let mut items = Vec::new();
    while let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch: {e}")))? {
        items.push(row_to_metadata(row)?);
    }
    Ok(items)
}

fn list_blocking(
    database: &Database,
    scope_kind: String,
    project_id: String,
) -> Result<Vec<SecretMetadata>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {SELECT_COLS} FROM vault_secret_metadata WHERE scope_kind = ?1 AND
             project_id = ?2 ORDER BY secret_key"
        ))
        .map_err(|e| PortError::Repository(format!("prepare list: {e}")))?;
    let mut rows = stmt
        .query(params![scope_kind, project_id])
        .map_err(|e| PortError::Repository(format!("query list: {e}")))?;
    let mut items = Vec::new();
    while let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("fetch: {e}")))? {
        items.push(row_to_metadata(row)?);
    }
    Ok(items)
}

fn find_blocking(
    database: &Database,
    scope_kind: String,
    project_id: String,
    key: String,
) -> Result<Option<SecretMetadata>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(&format!(
            "SELECT {SELECT_COLS} FROM vault_secret_metadata WHERE scope_kind = ?1 AND
             project_id = ?2 AND secret_key = ?3"
        ))
        .map_err(|e| PortError::Repository(format!("prepare find: {e}")))?;
    let mut rows = stmt
        .query(params![scope_kind, project_id, key])
        .map_err(|e| PortError::Repository(format!("query find: {e}")))?;
    let found = rows.next().map_err(|e| PortError::Repository(format!("fetch find: {e}")))?;
    found.map(row_to_metadata).transpose()
}

fn save_blocking(database: &Database, metadata: &SecretMetadata) -> Result<(), PortError> {
    let conn = database.open()?;
    let (kind, project_id) = encode_scope(metadata.scope());
    let slugs = encode_slugs(metadata.allowed_agent_profile_slugs())?;
    conn.execute(
        "INSERT INTO vault_secret_metadata (
            scope_kind, project_id, secret_key, label, description, allowed_slugs_json,
            created_at_unix_ms, updated_at_unix_ms
         ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)
         ON CONFLICT(scope_kind, project_id, secret_key) DO UPDATE SET
            label=excluded.label,
            description=excluded.description,
            allowed_slugs_json=excluded.allowed_slugs_json,
            updated_at_unix_ms=excluded.updated_at_unix_ms",
        params![
            kind,
            project_id,
            metadata.key().as_str(),
            metadata.label(),
            metadata.description(),
            slugs,
            metadata.created_at_unix_ms(),
            metadata.updated_at_unix_ms(),
        ],
    )
    .map_err(|e| PortError::Repository(format!("upsert vault metadata: {e}")))?;
    Ok(())
}

fn delete_blocking(
    database: &Database,
    scope_kind: String,
    project_id: String,
    key: String,
) -> Result<(), PortError> {
    let conn = database.open()?;
    conn.execute(
        "DELETE FROM vault_secret_metadata WHERE scope_kind = ?1 AND
         project_id = ?2 AND secret_key = ?3",
        params![scope_kind, project_id, key],
    )
    .map_err(|e| PortError::Repository(format!("delete vault metadata: {e}")))?;
    Ok(())
}

fn count_project_blocking(database: &Database, project_id: String) -> Result<u32, PortError> {
    let conn = database.open()?;
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM vault_secret_metadata WHERE scope_kind = 'project' AND project_id = ?1",
            params![project_id],
            |row| row.get(0),
        )
        .map_err(|e| PortError::Repository(format!("count project: {e}")))?;
    u32::try_from(count).map_err(|e| PortError::Repository(format!("count overflow: {e}")))
}

fn count_global_blocking(database: &Database) -> Result<u32, PortError> {
    let conn = database.open()?;
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM vault_secret_metadata WHERE scope_kind = 'global'",
            [],
            |row| row.get(0),
        )
        .map_err(|e| PortError::Repository(format!("count global: {e}")))?;
    u32::try_from(count).map_err(|e| PortError::Repository(format!("count overflow: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_global_metadata() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let slug = AgentProfileSlug::new("implementer").expect("slug");
        let meta = SecretMetadata::new(
            SecretScope::Global,
            SecretKey::new("OPENAI_API_KEY").expect("key"),
            "OpenAI",
            None,
            vec![slug],
            1,
        );
        save_blocking(&database, &meta).expect("save");
        let listed = list_blocking(&database, "global".to_owned(), String::new()).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].key().as_str(), "OPENAI_API_KEY");
    }

    #[test]
    fn global_resave_updates_single_row() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let slug = AgentProfileSlug::new("implementer").expect("slug");
        let mut meta = SecretMetadata::new(
            SecretScope::Global,
            SecretKey::new("OPENAI_API_KEY").expect("key"),
            "OpenAI",
            None,
            vec![slug.clone()],
            1,
        );
        save_blocking(&database, &meta).expect("save");
        meta.update_details("OpenAI v2".to_owned(), None, vec![slug], 2);
        save_blocking(&database, &meta).expect("resave");
        let listed = list_blocking(&database, "global".to_owned(), String::new()).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].label(), "OpenAI v2");
    }
}
