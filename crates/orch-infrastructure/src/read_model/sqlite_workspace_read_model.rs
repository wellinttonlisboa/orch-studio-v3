//! [`ReadModelIndex`] SQLite adapter for `~/.orch-v3/index.db`.

use std::path::{Path, PathBuf};

use orch_application::board::ports::BoardRepository;
use orch_application::knowledge::ports::{AdrRepository, MemoryRepository, ProjectRuleRepository};
use orch_application::project::ports::ProjectRepository;
use orch_application::quality::ports::SessionMetricRepository;
use orch_application::quality::summarize_metrics::project_summary;
use orch_application::read_model::ports::ReadModelIndex;
use orch_application::shared::ports::PortError;
use orch_application::skills::ports::SkillRepository;
use orch_application::sprints::ports::SprintRepository;
use orch_domain::{ProjectId, ReadModelStatus, SearchHitKind, SprintScope, WorkspaceSearchHit};
use rusqlite::{Connection, params};

use super::read_model_sources::ReadModelSources;
use super::workspace_index_paths::workspace_index_db_path;
use crate::shared::safe_project_path::guard_persistence_file_path;

/// Indexes registered projects into a rebuildable SQLite read model.
pub struct SqliteWorkspaceReadModel {
    db_path: PathBuf,
    sources: ReadModelSources,
}

impl SqliteWorkspaceReadModel {
    /// Production adapter using the default index path.
    #[must_use]
    pub fn new(sources: ReadModelSources) -> Self {
        Self { db_path: workspace_index_db_path(), sources }
    }

    #[cfg(test)]
    #[must_use]
    pub fn with_db_path(db_path: PathBuf, sources: ReadModelSources) -> Self {
        Self { db_path, sources }
    }
}

fn guard_db_path(path: &Path) -> Result<(), PortError> {
    guard_persistence_file_path(path, "read model database")
}

impl SqliteWorkspaceReadModel {
    async fn collect_bundles(
        &self,
        project_filter: Option<&ProjectId>,
    ) -> Result<Vec<CollectedBundle>, PortError> {
        let deps = IndexDeps {
            projects: self.sources.projects.as_ref(),
            boards: self.sources.boards.as_ref(),
            sprints: self.sources.sprints.as_ref(),
            skills: self.sources.skills.as_ref(),
            adrs: self.sources.adrs.as_ref(),
            memories: self.sources.memories.as_ref(),
            rules: self.sources.rules.as_ref(),
            metrics: self.sources.metrics.as_ref(),
        };
        let projects = match project_filter {
            Some(id) => {
                let Some(project) = deps.projects.find_by_id(id).await? else {
                    return Err(PortError::NotFound("project not found".into()));
                };
                vec![project]
            }
            None => deps.projects.list().await?,
        };
        let mut out = Vec::with_capacity(projects.len());
        for project in projects {
            let bundle = collect_project_bundle(&deps, project.id()).await?;
            out.push(CollectedBundle { project_id: project.id().clone(), bundle });
        }
        Ok(out)
    }
}

#[async_trait::async_trait]
impl ReadModelIndex for SqliteWorkspaceReadModel {
    async fn status(&self) -> Result<ReadModelStatus, PortError> {
        let path = self.db_path.clone();
        tokio::task::spawn_blocking(move || status_blocking(&path))
            .await
            .map_err(|e| PortError::Repository(format!("status join: {e}")))?
    }

    async fn rebuild(&self, project_id: Option<&ProjectId>) -> Result<(), PortError> {
        let bundles = self.collect_bundles(project_id).await?;
        let path = self.db_path.clone();
        let filter_pid = project_id.map(|id| id.as_str().to_owned());
        tokio::task::spawn_blocking(move || {
            rebuild_blocking_sql(&path, filter_pid.as_deref(), bundles)
        })
        .await
        .map_err(|e| PortError::Repository(format!("rebuild join: {e}")))?
    }

    async fn search(
        &self,
        query: &str,
        project_id: Option<&ProjectId>,
        limit: u32,
    ) -> Result<Vec<WorkspaceSearchHit>, PortError> {
        let Some(fts) = escape_fts_query(query) else {
            return Ok(Vec::new());
        };
        let path = self.db_path.clone();
        let project_filter = project_id.map(|id| id.as_str().to_owned());
        let limit_i64 = i64::from(limit);
        tokio::task::spawn_blocking(move || {
            search_blocking(&path, &fts, project_filter.as_deref(), limit_i64)
        })
        .await
        .map_err(|e| PortError::Repository(format!("search join: {e}")))?
    }
}

struct IndexDeps<'a> {
    projects: &'a dyn ProjectRepository,
    boards: &'a dyn BoardRepository,
    sprints: &'a dyn SprintRepository,
    skills: &'a dyn SkillRepository,
    adrs: &'a dyn AdrRepository,
    memories: &'a dyn MemoryRepository,
    rules: &'a dyn ProjectRuleRepository,
    metrics: &'a dyn SessionMetricRepository,
}

async fn collect_project_bundle(
    deps: &IndexDeps<'_>,
    project_id: &ProjectId,
) -> Result<ProjectBundle, PortError> {
    let board = deps.boards.load(project_id).await?;
    let sprint_scope = SprintScope::Project(project_id.clone());
    let sprints = deps.sprints.list_by_scope(&sprint_scope).await?;
    let skills = deps.skills.list(project_id).await?;
    let adrs = deps.adrs.list(project_id).await?;
    let memories = deps.memories.list(project_id).await?;
    let rules = deps.rules.list(project_id).await?;
    let metric_rows = deps.metrics.list(project_id).await?;
    let quality = project_summary(&metric_rows);
    Ok(ProjectBundle {
        board,
        sprints,
        skills,
        adrs,
        memories,
        rules,
        quality_total_runs: quality.total_runs(),
        quality_total_tokens: quality.total_tokens(),
        quality_total_cost_usd: quality.total_cost_usd(),
    })
}

struct CollectedBundle {
    project_id: ProjectId,
    bundle: ProjectBundle,
}

struct ProjectBundle {
    board: orch_domain::Board,
    sprints: Vec<orch_domain::Sprint>,
    skills: Vec<orch_domain::Skill>,
    adrs: Vec<orch_domain::Adr>,
    memories: Vec<orch_domain::ProjectMemory>,
    rules: Vec<orch_domain::ProjectRule>,
    quality_total_runs: u64,
    quality_total_tokens: u64,
    quality_total_cost_usd: f64,
}

fn open_connection(path: &Path) -> Result<Connection, PortError> {
    guard_db_path(path)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| PortError::Repository(format!("pragma: {e}")))?;
    ensure_schema(&conn)?;
    Ok(conn)
}

fn ensure_schema(conn: &Connection) -> Result<(), PortError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS read_model_meta (
            key TEXT PRIMARY KEY NOT NULL,
            value TEXT NOT NULL
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    drop_outdated_cards(conn)?;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS indexed_projects (
            project_id TEXT PRIMARY KEY NOT NULL
        );
        CREATE TABLE IF NOT EXISTS cards (
            project_id TEXT NOT NULL,
            card_id TEXT NOT NULL,
            title TEXT NOT NULL,
            description TEXT NOT NULL,
            stage TEXT NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL,
            PRIMARY KEY (project_id, card_id)
        );
        CREATE TABLE IF NOT EXISTS sprints (
            project_id TEXT NOT NULL,
            sprint_id TEXT NOT NULL,
            title TEXT NOT NULL,
            status TEXT NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL,
            PRIMARY KEY (project_id, sprint_id)
        );
        CREATE TABLE IF NOT EXISTS knowledge_items (
            project_id TEXT NOT NULL,
            item_id TEXT NOT NULL,
            title TEXT NOT NULL,
            body TEXT NOT NULL,
            updated_at_unix_ms INTEGER NOT NULL,
            PRIMARY KEY (project_id, item_id)
        );
        CREATE TABLE IF NOT EXISTS skills (
            project_id TEXT NOT NULL,
            slug TEXT NOT NULL,
            name TEXT NOT NULL,
            description TEXT NOT NULL,
            tags TEXT NOT NULL,
            PRIMARY KEY (project_id, slug)
        );
        CREATE TABLE IF NOT EXISTS quality_metrics (
            project_id TEXT PRIMARY KEY NOT NULL,
            total_runs INTEGER NOT NULL,
            total_tokens INTEGER NOT NULL,
            total_cost_usd REAL NOT NULL
        );
        CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
            project_id UNINDEXED,
            kind UNINDEXED,
            entity_id UNINDEXED,
            title,
            body,
            updated_at_unix_ms UNINDEXED,
            tokenize = 'porter unicode61'
        );
        ",
    )
    .map_err(|e| PortError::Repository(format!("schema: {e}")))?;
    set_meta(conn, "schema_version", &ReadModelStatus::CURRENT_SCHEMA_VERSION.to_string())?;
    Ok(())
}

/// The index is rebuilt from the boards, so a table of another shape is dropped, not converted.
fn drop_outdated_cards(conn: &Connection) -> Result<(), PortError> {
    let stored = get_meta(conn, "schema_version")?.and_then(|raw| raw.parse::<u32>().ok());
    if stored.is_some_and(|version| version < ReadModelStatus::CURRENT_SCHEMA_VERSION) {
        conn.execute_batch("DROP TABLE IF EXISTS cards;")
            .map_err(|e| PortError::Repository(format!("drop cards: {e}")))?;
    }
    Ok(())
}

fn set_meta(conn: &Connection, key: &str, value: &str) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO read_model_meta(key, value) VALUES(?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )
    .map_err(|e| PortError::Repository(format!("meta {key}: {e}")))?;
    Ok(())
}

fn get_meta(conn: &Connection, key: &str) -> Result<Option<String>, PortError> {
    let mut stmt = conn
        .prepare("SELECT value FROM read_model_meta WHERE key = ?1")
        .map_err(|e| PortError::Repository(format!("prepare meta: {e}")))?;
    let mut rows =
        stmt.query(params![key]).map_err(|e| PortError::Repository(format!("query meta: {e}")))?;
    if let Some(row) = rows.next().map_err(|e| PortError::Repository(format!("meta row: {e}")))? {
        let value: String =
            row.get(0).map_err(|e| PortError::Repository(format!("meta get: {e}")))?;
        return Ok(Some(value));
    }
    Ok(None)
}

fn status_blocking(path: &Path) -> Result<ReadModelStatus, PortError> {
    guard_db_path(path)?;
    if !path.exists() {
        return Ok(ReadModelStatus::new(
            ReadModelStatus::CURRENT_SCHEMA_VERSION,
            None,
            0,
            0,
            0,
            0,
            0,
        ));
    }
    let conn = open_connection(path)?;
    let version = get_meta(&conn, "schema_version")?
        .and_then(|v| v.parse().ok())
        .unwrap_or(ReadModelStatus::CURRENT_SCHEMA_VERSION);
    let last_rebuilt = get_meta(&conn, "last_rebuilt_unix_ms")?.and_then(|v| v.parse().ok());
    let count = |sql: &str| -> Result<u64, PortError> {
        let value: i64 = conn.query_row(sql, [], |row| row.get(0)).unwrap_or(0);
        Ok(u64::try_from(value.max(0)).unwrap_or(0))
    };
    Ok(ReadModelStatus::new(
        version,
        last_rebuilt,
        count("SELECT COUNT(*) FROM indexed_projects")?,
        count("SELECT COUNT(*) FROM cards")?,
        count("SELECT COUNT(*) FROM sprints")?,
        count("SELECT COUNT(*) FROM knowledge_items")?,
        count("SELECT COUNT(*) FROM skills")?,
    ))
}

fn rebuild_blocking_sql(
    path: &Path,
    project_filter: Option<&str>,
    bundles: Vec<CollectedBundle>,
) -> Result<(), PortError> {
    let conn = open_connection(path)?;
    let tx = conn.unchecked_transaction().map_err(|e| PortError::Repository(format!("tx: {e}")))?;

    if let Some(pid) = project_filter {
        for sql in [
            "DELETE FROM cards WHERE project_id = ?1",
            "DELETE FROM sprints WHERE project_id = ?1",
            "DELETE FROM knowledge_items WHERE project_id = ?1",
            "DELETE FROM skills WHERE project_id = ?1",
            "DELETE FROM quality_metrics WHERE project_id = ?1",
            "DELETE FROM indexed_projects WHERE project_id = ?1",
            "DELETE FROM search_index WHERE project_id = ?1",
        ] {
            tx.execute(sql, params![pid])
                .map_err(|e| PortError::Repository(format!("delete {sql}: {e}")))?;
        }
    } else {
        for sql in [
            "DELETE FROM cards",
            "DELETE FROM sprints",
            "DELETE FROM knowledge_items",
            "DELETE FROM skills",
            "DELETE FROM quality_metrics",
            "DELETE FROM indexed_projects",
            "DELETE FROM search_index",
        ] {
            tx.execute(sql, [])
                .map_err(|e| PortError::Repository(format!("truncate {sql}: {e}")))?;
        }
    }

    for entry in &bundles {
        index_project_rows(&tx, &entry.project_id, &entry.bundle)?;
    }

    let rebuilt_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(0));
    set_meta(&tx, "last_rebuilt_unix_ms", &rebuilt_ms.to_string())?;
    set_meta(&tx, "schema_version", &ReadModelStatus::CURRENT_SCHEMA_VERSION.to_string())?;
    tx.commit().map_err(|e| PortError::Repository(format!("commit: {e}")))?;
    Ok(())
}

fn index_project_rows(
    conn: &Connection,
    project_id: &ProjectId,
    bundle: &ProjectBundle,
) -> Result<(), PortError> {
    let pid = project_id.as_str();
    conn.execute("INSERT OR REPLACE INTO indexed_projects(project_id) VALUES (?1)", params![pid])
        .map_err(|e| PortError::Repository(format!("indexed_projects: {e}")))?;

    for card in bundle.board.cards() {
        let updated = 0_i64;
        conn.execute(
            "INSERT OR REPLACE INTO cards(project_id, card_id, title, description, stage, updated_at_unix_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                pid,
                card.id().as_str(),
                card.title(),
                card.description(),
                card.stage().as_str(),
                updated,
            ],
        )
        .map_err(|e| PortError::Repository(format!("card insert: {e}")))?;
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Card,
            card.id().as_str(),
            card.title(),
            card.description(),
            updated,
        )?;
    }

    for sprint in &bundle.sprints {
        let updated = sprint.updated_at_unix_ms();
        conn.execute(
            "INSERT OR REPLACE INTO sprints(project_id, sprint_id, title, status, updated_at_unix_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                pid,
                sprint.id().as_str(),
                sprint.name(),
                sprint.status().as_str(),
                updated,
            ],
        )
        .map_err(|e| PortError::Repository(format!("sprint insert: {e}")))?;
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Sprint,
            sprint.id().as_str(),
            sprint.name(),
            sprint.goal(),
            updated,
        )?;
    }

    for skill in &bundle.skills {
        let tags = skill.tags().join(",");
        conn.execute(
            "INSERT OR REPLACE INTO skills(project_id, slug, name, description, tags)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![pid, skill.slug().as_str(), skill.name(), skill.description(), tags,],
        )
        .map_err(|e| PortError::Repository(format!("skill insert: {e}")))?;
        let body = format!("{}\n{}", skill.description(), tags);
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Skill,
            skill.slug().as_str(),
            skill.name(),
            &body,
            0,
        )?;
    }

    for adr in &bundle.adrs {
        let body = format!("{} {} {}", adr.context(), adr.decision(), adr.consequences());
        insert_knowledge_row(
            conn,
            pid,
            &format!("adr-{}", adr.id().as_str()),
            adr.title(),
            &body,
            0,
        )?;
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Knowledge,
            &format!("adr-{}", adr.id().as_str()),
            adr.title(),
            &body,
            0,
        )?;
    }
    for memory in &bundle.memories {
        insert_knowledge_row(
            conn,
            pid,
            &format!("memory-{}", memory.id().as_str()),
            memory.title(),
            memory.content(),
            0,
        )?;
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Knowledge,
            &format!("memory-{}", memory.id().as_str()),
            memory.title(),
            memory.content(),
            0,
        )?;
    }
    for rule in &bundle.rules {
        let body = format!("{} {}", rule.description(), rule.pattern());
        insert_knowledge_row(
            conn,
            pid,
            &format!("rule-{}", rule.id().as_str()),
            rule.name(),
            &body,
            0,
        )?;
        insert_search_row(
            conn,
            pid,
            SearchHitKind::Knowledge,
            &format!("rule-{}", rule.id().as_str()),
            rule.name(),
            &body,
            0,
        )?;
    }

    conn.execute(
        "INSERT OR REPLACE INTO quality_metrics(project_id, total_runs, total_tokens, total_cost_usd)
         VALUES (?1, ?2, ?3, ?4)",
        params![
            pid,
            i64::try_from(bundle.quality_total_runs).unwrap_or(i64::MAX),
            i64::try_from(bundle.quality_total_tokens).unwrap_or(i64::MAX),
            bundle.quality_total_cost_usd,
        ],
    )
    .map_err(|e| PortError::Repository(format!("quality insert: {e}")))?;

    Ok(())
}

fn insert_knowledge_row(
    conn: &Connection,
    project_id: &str,
    item_id: &str,
    title: &str,
    body: &str,
    updated: i64,
) -> Result<(), PortError> {
    conn.execute(
        "INSERT OR REPLACE INTO knowledge_items(project_id, item_id, title, body, updated_at_unix_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![project_id, item_id, title, body, updated],
    )
    .map_err(|e| PortError::Repository(format!("knowledge insert: {e}")))?;
    Ok(())
}

fn insert_search_row(
    conn: &Connection,
    project_id: &str,
    kind: SearchHitKind,
    entity_id: &str,
    title: &str,
    body: &str,
    updated: i64,
) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO search_index(project_id, kind, entity_id, title, body, updated_at_unix_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![project_id, kind.as_str(), entity_id, title, body, updated],
    )
    .map_err(|e| PortError::Repository(format!("fts insert: {e}")))?;
    Ok(())
}

fn search_blocking(
    path: &Path,
    fts_query: &str,
    project_id: Option<&str>,
    limit: i64,
) -> Result<Vec<WorkspaceSearchHit>, PortError> {
    guard_db_path(path)?;
    if fts_query.is_empty() {
        return Ok(Vec::new());
    }
    if !path.exists() {
        return Ok(Vec::new());
    }
    let conn = open_connection(path)?;
    let sql = project_id.map_or(
        "SELECT project_id, kind, entity_id, title, body, updated_at_unix_ms
         FROM search_index
         WHERE search_index MATCH ?1
         ORDER BY updated_at_unix_ms DESC
         LIMIT ?2",
        |_| {
            "SELECT project_id, kind, entity_id, title, body, updated_at_unix_ms
         FROM search_index
         WHERE project_id = ?2 AND search_index MATCH ?1
         ORDER BY updated_at_unix_ms DESC
         LIMIT ?3"
        },
    );
    let mut stmt =
        conn.prepare(sql).map_err(|e| PortError::Repository(format!("search prepare: {e}")))?;
    let rows = if let Some(pid) = project_id {
        stmt.query_map(params![fts_query, pid, limit], map_search_row)
    } else {
        stmt.query_map(params![fts_query, limit], map_search_row)
    }
    .map_err(|e| PortError::Repository(format!("search query: {e}")))?;

    let mut hits = Vec::new();
    for row in rows {
        hits.push(row.map_err(|e| PortError::Repository(format!("search row: {e}")))?);
    }
    Ok(hits)
}

fn map_search_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<WorkspaceSearchHit> {
    let project_raw: String = row.get(0)?;
    let kind_raw: String = row.get(1)?;
    let entity_id: String = row.get(2)?;
    let title: String = row.get(3)?;
    let body: String = row.get(4)?;
    let updated: i64 = row.get(5)?;
    let project_id = ProjectId::new(project_raw).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            0,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, "project id")),
        )
    })?;
    let kind = SearchHitKind::from_str_token(&kind_raw).map_err(|_| {
        rusqlite::Error::FromSqlConversionFailure(
            1,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(std::io::ErrorKind::InvalidData, "kind")),
        )
    })?;
    let snippet: String = body.chars().take(160).collect();
    Ok(WorkspaceSearchHit::new(project_id, entity_id, kind, title, snippet, updated))
}

fn escape_fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = raw
        .split_whitespace()
        .filter_map(|term| {
            let stripped = term.replace('"', "");
            if stripped.is_empty() { None } else { Some(format!("\"{stripped}\"")) }
        })
        .collect();
    if terms.is_empty() { None } else { Some(terms.join(" ")) }
}

#[cfg(test)]
mod tests {
    use super::{escape_fts_query, guard_db_path, search_blocking, status_blocking};
    use tempfile::TempDir;

    #[test]
    fn fts_escape_quotes_terms() {
        assert_eq!(escape_fts_query("hello world").as_deref(), Some("\"hello\" \"world\""));
    }

    #[test]
    fn fts_quote_only_queries_yield_no_match() {
        assert_eq!(escape_fts_query("\""), None);
        assert_eq!(escape_fts_query("\"\"\""), None);
    }

    #[test]
    fn search_blocking_empty_fts_returns_empty_without_db() {
        let dir = TempDir::new().expect("dir");
        let path = dir.path().join("missing.db");
        let hits = search_blocking(&path, "", None, 10).expect("search");
        assert_eq!(hits.len(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn status_rejects_dangling_symlink_database() {
        let dir = TempDir::new().expect("dir");
        let missing = dir.path().join("missing.db");
        let link = dir.path().join("index.db");
        std::os::unix::fs::symlink(&missing, &link).expect("symlink");
        assert!(!link.exists());
        guard_db_path(&link).expect_err("guard");
        status_blocking(&link).expect_err("status");
        search_blocking(&link, "hello", None, 10).expect_err("search");
    }
}
