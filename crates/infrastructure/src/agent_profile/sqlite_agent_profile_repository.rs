//! SQLite [`AgentProfileRepository`].

use application::agent_profile::ports::AgentProfileRepository;
use application::shared::ports::PortError;
use domain::agent::AgentError;
use domain::{
    AgentKindSlug, AgentProfile, AgentProfileError, AgentProfileId, AgentProfileParams,
    AgentProfileSlug, CardStage, ModelId, PermissionCeiling, ReasoningEffort,
};
use rusqlite::{Row, params};

use crate::shared::database::Database;

/// SQLite-backed global profile store.
pub struct SqliteAgentProfileRepository {
    database: Database,
}

impl SqliteAgentProfileRepository {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn encode_stages(stages: &[CardStage]) -> Result<String, PortError> {
    let tokens: Vec<&str> = stages.iter().map(|s| s.as_str()).collect();
    serde_json::to_string(&tokens).map_err(|e| PortError::Repository(format!("encode stages: {e}")))
}

fn decode_stages(raw: &str) -> Result<Vec<CardStage>, PortError> {
    let tokens: Vec<String> = serde_json::from_str(raw)
        .map_err(|e| PortError::Repository(format!("decode stages: {e}")))?;
    let mut out = Vec::with_capacity(tokens.len());
    for token in tokens {
        let stage = CardStage::from_work_token(&token)
            .ok_or_else(|| PortError::Repository(format!("invalid stage: {token}")))?;
        // Two stages that became one leave its name twice.
        if !out.contains(&stage) {
            out.push(stage);
        }
    }
    Ok(out)
}

fn encode_strings(values: &[String]) -> Result<String, PortError> {
    serde_json::to_string(values).map_err(|e| PortError::Repository(format!("encode json: {e}")))
}

fn decode_strings(raw: &str) -> Result<Vec<String>, PortError> {
    serde_json::from_str(raw).map_err(|e| PortError::Repository(format!("decode json: {e}")))
}

fn repo_row_err(column: &str, err: rusqlite::Error) -> PortError {
    PortError::Repository(format!("column {column}: {err}"))
}

fn row_to_profile(row: &Row<'_>) -> Result<AgentProfile, PortError> {
    let id_raw: String = row.get(0).map_err(|e| repo_row_err("id", e))?;
    let id = AgentProfileId::new(id_raw).map_err(map_domain)?;
    let slug_raw: String = row.get(1).map_err(|e| repo_row_err("slug", e))?;
    let slug = AgentProfileSlug::new(slug_raw).map_err(map_domain)?;
    let name: String = row.get(2).map_err(|e| repo_row_err("name", e))?;
    let role: String = row.get(3).map_err(|e| repo_row_err("role", e))?;
    let provider_raw: String = row.get(4).map_err(|e| repo_row_err("provider_id", e))?;
    let provider_id = AgentKindSlug::new(provider_raw).map_err(map_agent_slug)?;
    let model_raw: String = row.get(5).map_err(|e| repo_row_err("model_id", e))?;
    let model_id = ModelId::new(model_raw).map_err(map_domain)?;
    let reasoning_raw: String = row.get(6).map_err(|e| repo_row_err("reasoning_effort", e))?;
    let reasoning = ReasoningEffort::from_str_token(&reasoning_raw).map_err(map_domain)?;
    let ceiling_raw: String = row.get(7).map_err(|e| repo_row_err("permission_ceiling", e))?;
    let ceiling = PermissionCeiling::from_str_token(&ceiling_raw).map_err(map_domain)?;
    let stages_raw: String = row.get(8).map_err(|e| repo_row_err("stage_bindings_json", e))?;
    let stages = decode_stages(&stages_raw)?;
    let skills_raw: String = row.get(9).map_err(|e| repo_row_err("skill_ids_json", e))?;
    let skill_ids = decode_strings(&skills_raw)?;
    let mcp_raw: String = row.get(10).map_err(|e| repo_row_err("allowed_mcp_servers_json", e))?;
    let mcp = decode_strings(&mcp_raw)?;
    let system_instructions: Option<String> =
        row.get(11).map_err(|e| repo_row_err("system_instructions", e))?;
    let is_builtin: i64 = row.get(12).map_err(|e| repo_row_err("is_builtin", e))?;
    let params = AgentProfileParams {
        id,
        slug,
        name,
        role,
        provider_id,
        model_id,
        reasoning_effort: reasoning,
        permission_ceiling: ceiling,
        stage_bindings: stages,
        skill_ids,
        allowed_mcp_servers: mcp,
        system_instructions,
        is_builtin: is_builtin != 0,
    };
    AgentProfile::from_params(params).map_err(map_domain)
}

fn map_domain(err: AgentProfileError) -> PortError {
    PortError::Repository(err.to_string())
}

fn map_agent_slug(err: AgentError) -> PortError {
    PortError::Repository(err.to_string())
}

#[async_trait::async_trait]
impl AgentProfileRepository for SqliteAgentProfileRepository {
    async fn list(&self) -> Result<Vec<AgentProfile>, PortError> {
        let database = self.database.clone();
        tokio::task::spawn_blocking(move || list_blocking(&database))
            .await
            .map_err(|e| PortError::Repository(format!("join list profiles: {e}")))?
    }

    async fn find_by_slug(
        &self,
        slug: &AgentProfileSlug,
    ) -> Result<Option<AgentProfile>, PortError> {
        let database = self.database.clone();
        let slug_token = slug.as_str().to_owned();
        tokio::task::spawn_blocking(move || find_slug_blocking(&database, &slug_token))
            .await
            .map_err(|e| PortError::Repository(format!("join find slug: {e}")))?
    }

    async fn find_by_id(&self, id: &AgentProfileId) -> Result<Option<AgentProfile>, PortError> {
        let database = self.database.clone();
        let id_token = id.as_str().to_owned();
        tokio::task::spawn_blocking(move || find_id_blocking(&database, &id_token))
            .await
            .map_err(|e| PortError::Repository(format!("join find id: {e}")))?
    }

    async fn save(&self, profile: &AgentProfile) -> Result<(), PortError> {
        let database = self.database.clone();
        let snapshot = profile.clone();
        tokio::task::spawn_blocking(move || save_blocking(&database, &snapshot))
            .await
            .map_err(|e| PortError::Repository(format!("join save profile: {e}")))?
    }

    async fn delete(&self, slug: &AgentProfileSlug) -> Result<(), PortError> {
        let database = self.database.clone();
        let slug_token = slug.as_str().to_owned();
        tokio::task::spawn_blocking(move || delete_blocking(&database, &slug_token))
            .await
            .map_err(|e| PortError::Repository(format!("join delete profile: {e}")))?
    }
}

fn list_blocking(database: &Database) -> Result<Vec<AgentProfile>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, slug, name, role, provider_id, model_id, reasoning_effort, permission_ceiling,
                    stage_bindings_json, skill_ids_json, allowed_mcp_servers_json, system_instructions, is_builtin
             FROM agent_profiles ORDER BY slug",
        )
        .map_err(|e| PortError::Repository(format!("prepare list: {e}")))?;
    let mut rows = stmt.query([]).map_err(|e| PortError::Repository(format!("query list: {e}")))?;
    let mut items = Vec::new();
    while let Some(row) =
        rows.next().map_err(|e| PortError::Repository(format!("fetch list: {e}")))?
    {
        items.push(row_to_profile(row)?);
    }
    Ok(items)
}

fn find_slug_blocking(database: &Database, slug: &str) -> Result<Option<AgentProfile>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, slug, name, role, provider_id, model_id, reasoning_effort, permission_ceiling,
                    stage_bindings_json, skill_ids_json, allowed_mcp_servers_json, system_instructions, is_builtin
             FROM agent_profiles WHERE slug = ?1",
        )
        .map_err(|e| PortError::Repository(format!("prepare find: {e}")))?;
    let mut rows =
        stmt.query(params![slug]).map_err(|e| PortError::Repository(format!("query find: {e}")))?;
    let found = rows.next().map_err(|e| PortError::Repository(format!("fetch find: {e}")))?;
    found.map(row_to_profile).transpose()
}

fn find_id_blocking(database: &Database, id: &str) -> Result<Option<AgentProfile>, PortError> {
    let conn = database.open()?;
    let mut stmt = conn
        .prepare(
            "SELECT id, slug, name, role, provider_id, model_id, reasoning_effort, permission_ceiling,
                    stage_bindings_json, skill_ids_json, allowed_mcp_servers_json, system_instructions, is_builtin
             FROM agent_profiles WHERE id = ?1",
        )
        .map_err(|e| PortError::Repository(format!("prepare find id: {e}")))?;
    let mut rows = stmt
        .query(params![id])
        .map_err(|e| PortError::Repository(format!("query find id: {e}")))?;
    let found = rows.next().map_err(|e| PortError::Repository(format!("fetch find id: {e}")))?;
    found.map(row_to_profile).transpose()
}

fn save_blocking(database: &Database, profile: &AgentProfile) -> Result<(), PortError> {
    let conn = database.open()?;
    let stages = encode_stages(profile.stage_bindings())?;
    let skills = encode_strings(profile.skill_ids())?;
    let mcp = encode_strings(profile.allowed_mcp_servers())?;
    conn.execute(
        "INSERT INTO agent_profiles (id, slug, name, role, provider_id, model_id, reasoning_effort, permission_ceiling,
            stage_bindings_json, skill_ids_json, allowed_mcp_servers_json, system_instructions, is_builtin)
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)
         ON CONFLICT(slug) DO UPDATE SET
            name=excluded.name, role=excluded.role, provider_id=excluded.provider_id, model_id=excluded.model_id,
            reasoning_effort=excluded.reasoning_effort, permission_ceiling=excluded.permission_ceiling,
            stage_bindings_json=excluded.stage_bindings_json, skill_ids_json=excluded.skill_ids_json,
            allowed_mcp_servers_json=excluded.allowed_mcp_servers_json, system_instructions=excluded.system_instructions,
            is_builtin=excluded.is_builtin",
        params![
            profile.id().as_str(),
            profile.slug().as_str(),
            profile.name(),
            profile.role(),
            profile.provider_id().as_str(),
            profile.model_id().as_str(),
            profile.reasoning_effort().as_str(),
            profile.permission_ceiling().as_str(),
            stages,
            skills,
            mcp,
            profile.system_instructions(),
            i64::from(profile.is_builtin()),
        ],
    )
    .map_err(|e| PortError::Repository(format!("upsert profile: {e}")))?;
    Ok(())
}

fn delete_blocking(database: &Database, slug: &str) -> Result<(), PortError> {
    let conn = database.open()?;
    let flag = match conn.query_row(
        "SELECT is_builtin FROM agent_profiles WHERE slug = ?1",
        params![slug],
        |row| row.get::<_, i64>(0),
    ) {
        Ok(value) => value,
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(()),
        Err(e) => return Err(PortError::Repository(format!("select builtin: {e}"))),
    };
    if flag != 0 {
        return Err(PortError::invalid("agent_profile.builtin_is_fixed", ""));
    }
    conn.execute("DELETE FROM agent_profiles WHERE slug = ?1", params![slug])
        .map_err(|e| PortError::Repository(format!("delete profile: {e}")))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::builtin_agent_profiles;

    #[test]
    fn round_trip_builtin_seed() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let seeds = builtin_agent_profiles().expect("builtins");
        for profile in &seeds {
            save_blocking(&database, profile).expect("save");
        }
        let listed = list_blocking(&database).expect("list");
        assert_eq!(listed.len(), 6);
    }
}
