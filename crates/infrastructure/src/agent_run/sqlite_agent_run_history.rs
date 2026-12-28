//! SQLite [`AgentRunHistory`].

use application::agent_run::AgentRunSummary;
use application::agent_run::ports::AgentRunHistory;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentRunId, AgentRunOwner, AgentRunRecord, AgentRunStatus, ProjectId};
use rusqlite::{Connection, OptionalExtension, params};
use tracing::warn;

use std::sync::Arc;

use super::run_keeper::RunKeeper;
use super::run_pieces::{NewPieces, WrittenRuns, read_pieces};
use super::stored_agent_run::{StoredPieces, StoredSummary, StoredWork};
use crate::shared::database::Database;

/// Runs kept for each owner. A run may take a few hundred kilobytes, and in a conversation each
/// message is one.
const fn kept(owner: &AgentRunOwner) -> u32 {
    match owner {
        AgentRunOwner::Card(_) => 30,
        AgentRunOwner::Conversation(_) => 100,
    }
}

/// The last runs of each card and of each conversation, on this machine.
pub struct SqliteAgentRunHistory {
    database: Database,
    keeper: Arc<RunKeeper>,
    /// What is already kept of the runs that happen here.
    written: Arc<WrittenRuns>,
}

impl SqliteAgentRunHistory {
    #[must_use]
    pub fn new(database: Database) -> Self {
        let dir = database.path().parent().map_or_default(|dir| dir.join("locks"));
        Self { database, keeper: Arc::new(RunKeeper::new(dir)), written: Arc::default() }
    }

    /// Ends the runs whose app closed in the middle, so that what they did can be read.
    async fn end_interrupted(&self) -> Result<(), PortError> {
        let keeper = Arc::clone(&self.keeper);
        self.database.run(move |conn| end_interrupted(conn, &keeper)).await
    }
}

fn failed(error: &impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("agent runs: {error}"))
}

fn end_interrupted(conn: &Connection, keeper: &RunKeeper) -> Result<(), PortError> {
    let names: Vec<String> = conn
        .prepare("SELECT DISTINCT keeper FROM agent_runs WHERE keeper IS NOT NULL")
        .and_then(|mut found| found.query_map([], |row| row.get(0))?.collect())
        .map_err(|e| failed(&e))?;
    for name in names.iter().filter(|name| keeper.is_gone(name)) {
        let rows: Vec<(String, String, String, String)> = conn
            .prepare("SELECT id, owner, summary, body FROM agent_runs WHERE keeper = ?1")
            .and_then(|mut found| {
                found
                    .query_map([name], |row| {
                        Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
                    })?
                    .collect()
            })
            .map_err(|e| failed(&e))?;
        for (id, owner, summary, body) in rows {
            let ended = read_pieces(conn, &id).map_err(|e| failed(&e)).and_then(|pieces| {
                let Some(mut record) = restore(&owner, &summary, &body, pieces)? else {
                    return Ok(None);
                };
                record.interrupt();
                Ok(Some((written(&record)?, NewPieces::whole(&record).map_err(|e| failed(&e))?)))
            });
            // One that cannot be read must not be tried again forever.
            let ended = ended.unwrap_or_else(|error: PortError| {
                warn!(%error, %id, "an interrupted run cannot be read");
                None
            });
            let work = conn.unchecked_transaction().map_err(|e| failed(&e))?;
            let ((summary, body), pieces) = match ended {
                Some((texts, pieces)) => (texts, Some(pieces)),
                None => ((summary, body), None),
            };
            let changed = work
                .execute(
                    "UPDATE agent_runs SET summary = ?1, body = ?2, keeper = NULL
                     WHERE id = ?3 AND keeper = ?4",
                    params![summary, body, id, name],
                )
                .map_err(|e| failed(&e))?;
            if let Some(pieces) = pieces.filter(|_| changed > 0) {
                pieces.write(&work, &id).map_err(|e| failed(&e))?;
            }
            work.commit().map_err(|e| failed(&e))?;
        }
        keeper.clear(name);
    }
    Ok(())
}

/// The summary and the rest of a run, as the database has them.
fn written(record: &AgentRunRecord) -> Result<(String, String), PortError> {
    let summary = StoredSummary::new(AgentRunSummary::from(record));
    Ok((
        serde_json::to_string(&summary).map_err(|e| failed(&e))?,
        serde_json::to_string(&StoredWork::new(record)).map_err(|e| failed(&e))?,
    ))
}

/// Nothing when a value is not valid anymore.
fn restore(
    owner: &str,
    summary: &str,
    body: &str,
    pieces: StoredPieces,
) -> Result<Option<AgentRunRecord>, PortError> {
    let summary: StoredSummary = serde_json::from_str(summary).map_err(|e| failed(&e))?;
    let work: StoredWork = serde_json::from_str(body).map_err(|e| failed(&e))?;
    let summary = AgentRunOwner::from_key(owner).and_then(|owner| summary.restore(owner));
    Ok(summary.map(|summary| work.restore(summary, pieces)))
}

fn restore_summary(owner: AgentRunOwner, summary: &str) -> Option<AgentRunSummary> {
    let read = serde_json::from_str::<StoredSummary>(summary);
    read.inspect_err(|error| warn!(%error, "skip unreadable run")).ok()?.restore(owner)
}

#[async_trait]
impl AgentRunHistory for SqliteAgentRunHistory {
    async fn save(&self, project_id: &ProjectId, record: &AgentRunRecord) -> Result<(), PortError> {
        let run = &record.snapshot;
        let (id, owner) = (run.id().as_str().to_owned(), run.owner().key());
        let kept = kept(run.owner());
        let project = project_id.as_str().to_owned();
        let started = i64::try_from(run.started_at_unix_ms()).unwrap_or(i64::MAX);
        let happening = run.status() == AgentRunStatus::Running;
        let keeper = happening.then(|| self.keeper.sign()).transpose()?;
        let (summary, body) = written(record)?;
        let pieces = self.written.news(record).map_err(|e| failed(&e))?;
        let saved = self
            .database
            .run(move |conn| {
                let work = conn.unchecked_transaction().map_err(|e| failed(&e))?;
                // Replacing the row would take its pieces away.
                work.execute(
                    "INSERT INTO agent_runs
                     (id, project_id, owner, started_at_unix_ms, summary, body, keeper)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                     ON CONFLICT (id) DO UPDATE SET
                        summary = excluded.summary, body = excluded.body, keeper = excluded.keeper",
                    params![id, project, owner, started, summary, body, keeper],
                )
                .map_err(|e| failed(&e))?;
                pieces.write(&work, &id).map_err(|e| failed(&e))?;
                if !happening {
                    work.execute(
                        "DELETE FROM agent_runs WHERE id IN (
                            SELECT id FROM agent_runs WHERE project_id = ?1 AND owner = ?2
                            ORDER BY started_at_unix_ms DESC LIMIT -1 OFFSET ?3)",
                        params![project, owner, kept],
                    )
                    .map_err(|e| failed(&e))?;
                }
                work.commit().map_err(|e| failed(&e))
            })
            .await;
        if saved.is_err() || !happening {
            // Nobody knows what is there: the next one writes everything.
            self.written.forget(run.id());
        }
        saved
    }

    async fn find(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunRecord>, PortError> {
        self.end_interrupted().await?;
        let (project, id) = (project_id.as_str().to_owned(), run_id.as_str().to_owned());
        let row: Option<([String; 3], StoredPieces)> = self
            .database
            .run(move |conn| {
                let row = conn
                    .query_row(
                        "SELECT owner, summary, body FROM agent_runs
                         WHERE project_id = ?1 AND id = ?2 AND keeper IS NULL",
                        params![project, id],
                        |row| Ok([row.get(0)?, row.get(1)?, row.get(2)?]),
                    )
                    .optional()
                    .map_err(|e| failed(&e))?;
                let pieces = |row| Ok((row, read_pieces(conn, &id).map_err(|e| failed(&e))?));
                row.map(pieces).transpose()
            })
            .await?;
        let Some(([owner, summary, body], pieces)) = row else { return Ok(None) };
        restore(&owner, &summary, &body, pieces)
    }

    async fn list(
        &self,
        project_id: &ProjectId,
        owner: &AgentRunOwner,
    ) -> Result<Vec<AgentRunSummary>, PortError> {
        self.end_interrupted().await?;
        let (project, key) = (project_id.as_str().to_owned(), owner.key());
        let rows = self
            .database
            .run(move |conn| {
                let mut found = conn
                    .prepare(
                        "SELECT summary FROM agent_runs
                         WHERE project_id = ?1 AND owner = ?2 AND keeper IS NULL
                         ORDER BY started_at_unix_ms DESC",
                    )
                    .map_err(|e| failed(&e))?;
                found
                    .query_map(params![project, key], |row| row.get(0))
                    .and_then(Iterator::collect::<Result<Vec<String>, _>>)
                    .map_err(|e| failed(&e))
            })
            .await?;
        let read = rows.iter().filter_map(|summary| restore_summary(owner.clone(), summary));
        Ok(read.collect())
    }

    async fn ended_since(
        &self,
        unix_ms: u64,
    ) -> Result<Vec<(ProjectId, AgentRunSummary)>, PortError> {
        self.end_interrupted().await?;
        let since = i64::try_from(unix_ms).unwrap_or(i64::MAX);
        let rows = self
            .database
            .run(move |conn| {
                let mut found = conn
                    .prepare(
                        "SELECT project_id, owner, summary FROM agent_runs
                         WHERE keeper IS NULL AND json_valid(summary)
                         AND json_extract(summary, '$.finished_at') >= ?1
                         ORDER BY json_extract(summary, '$.finished_at') DESC",
                    )
                    .map_err(|e| failed(&e))?;
                found
                    .query_map([since], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                    .and_then(Iterator::collect::<Result<Vec<(String, String, String)>, _>>)
                    .map_err(|e| failed(&e))
            })
            .await?;
        let read = rows.into_iter().filter_map(|(project, owner, summary)| {
            let owner = AgentRunOwner::from_key(&owner)?;
            Some((ProjectId::new(project).ok()?, restore_summary(owner, &summary)?))
        });
        Ok(read.collect())
    }

    async fn last_of_cards(
        &self,
        project_id: &ProjectId,
    ) -> Result<Vec<AgentRunSummary>, PortError> {
        self.end_interrupted().await?;
        let project = project_id.as_str().to_owned();
        let rows = self
            .database
            .run(move |conn| {
                // With one max(), SQLite takes the other columns from the row that has it.
                let mut found = conn
                    .prepare(
                        "SELECT owner, summary, MAX(started_at_unix_ms) AS started FROM agent_runs
                         WHERE project_id = ?1 AND keeper IS NULL
                         GROUP BY owner, json_extract(summary, '$.stage')
                         ORDER BY started DESC",
                    )
                    .map_err(|e| failed(&e))?;
                found
                    .query_map([project], |row| Ok((row.get(0)?, row.get(1)?)))
                    .and_then(Iterator::collect::<Result<Vec<(String, String)>, _>>)
                    .map_err(|e| failed(&e))
            })
            .await?;
        let read = rows.iter().filter_map(|(owner, summary)| {
            let owner = AgentRunOwner::from_key(owner)
                .filter(|owner| matches!(owner, AgentRunOwner::Card(_)))?;
            restore_summary(owner, summary)
        });
        Ok(read.collect())
    }

    async fn forget(&self, project_id: &ProjectId, owner: &AgentRunOwner) -> Result<(), PortError> {
        let (project, owner) = (project_id.as_str().to_owned(), owner.key());
        self.database
            .run(move |conn| {
                conn.execute(
                    "DELETE FROM agent_runs WHERE project_id = ?1 AND owner = ?2",
                    params![project, owner],
                )
                .map(|_| ())
                .map_err(|e| failed(&e))
            })
            .await
    }
}

#[cfg(test)]
mod tests {
    use domain::{
        AgentAsk, AgentItemKind, AgentItemState, AgentOutputChange, AgentRequestAnswer,
        AgentRunFailure, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentUsage,
        AskedOption, AskedQuestion, CardId, CardStage, FileChange, FileChangeKind, PlanStep,
        PlanStepState, QuestionAnswer, RunAllowance, UsageLimit,
    };

    use super::*;

    fn owner(card: &str) -> AgentRunOwner {
        AgentRunOwner::Card(CardId::new(card).expect("id"))
    }

    fn record(id: u64, card: &str) -> AgentRunRecord {
        AgentRunRecord::new(AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(format!("run-{card}-{id}")).expect("id"),
            owner: owner(card),
            stage: Some(CardStage::Implement),
            provider_slug: "codex_cli".to_owned(),
            status: AgentRunStatus::Running,
            takes_answers: true,
            started_at_unix_ms: id,
            finished_at_unix_ms: None,
        }))
    }

    #[tokio::test]
    async fn a_run_comes_back_as_it_was() {
        let dir = tempfile::tempdir().expect("temp");
        let history = SqliteAgentRunHistory::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p").expect("id");
        let mut run = record(1, "a");
        let file = FileChange::with_lines(
            "a.rs".to_owned(),
            FileChangeKind::Created,
            vec![domain::DiffLine {
                kind: domain::DiffLineKind::Added,
                number: Some(1),
                text: "x".to_owned(),
            }],
        );
        let step = PlanStep { text: "Do".to_owned(), state: PlanStepState::InProgress };
        let question = AskedQuestion {
            id: "0".to_owned(),
            text: "Color?".to_owned(),
            options: vec![AskedOption { label: "Red".to_owned(), description: String::new() }],
            picks_many: false,
        };
        let asked = AgentOutputChange::Asked {
            id: "q".to_owned(),
            kind: AgentItemKind::Question { texts: vec!["Color?".to_owned()] },
            ask: AgentAsk::Questions(vec![question]),
        };
        let permission = AgentOutputChange::Asked {
            id: "p".to_owned(),
            kind: AgentItemKind::Command { command: "ls".to_owned(), exit_code: None },
            ask: AgentAsk::Permission {
                reason: "why".to_owned(),
                for_run: RunAllowance::Matching(vec!["ls *".to_owned()]),
            },
        };
        for change in [
            AgentOutputChange::Plan(vec![step]),
            AgentOutputChange::Finished {
                id: "f".to_owned(),
                state: AgentItemState::Completed,
                kind: Some(AgentItemKind::FileChange { files: vec![file.clone(), file] }),
                output: "ok".to_owned(),
            },
            asked,
            AgentOutputChange::Usage(AgentUsage { input_tokens: Some(3), ..AgentUsage::default() }),
            AgentOutputChange::Limit(UsageLimit { resets_at_unix_ms: None }),
            AgentOutputChange::Model("m".to_owned()),
            AgentOutputChange::Answer("bye".to_owned()),
        ] {
            run.apply(change, 2);
        }
        let words = QuestionAnswer { question_id: "0".to_owned(), words: vec!["Red".to_owned()] };
        run.answer("q", AgentRequestAnswer::Answer(vec![words]), 3).expect("fits");
        run.apply(permission, 4);
        run.keep_raw("raw\n");
        let failure = AgentRunFailure::new("agent_run.exited", "1");
        run.end(AgentRunStatus::Failed, Some(failure), 9);

        history.save(&project, &run).await.expect("save");
        let found = history.find(&project, run.snapshot.id()).await.expect("find");
        assert_eq!(found, Some(run));
        let other = ProjectId::new("other").expect("id");
        let run = AgentRunId::new("run-a-1").expect("id");
        assert_eq!(history.find(&other, &run).await.expect("find"), None);
        let listed = history.list(&project, &owner("a")).await;
        assert_eq!(listed.expect("list")[0].changed_files, 1);
    }

    #[tokio::test]
    async fn a_run_that_happens_only_writes_what_changed() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let history = SqliteAgentRunHistory::new(database.clone());
        let project = ProjectId::new("p").expect("id");
        let say = |id: &str, text: &str| AgentOutputChange::Appended {
            id: id.to_owned(),
            reasoning: false,
            text: text.to_owned(),
        };
        let marked = || -> (u32, u32) {
            let conn = database.open().expect("open");
            let count = |sql: &str| conn.query_row(sql, [], |row| row.get(0)).expect("count");
            (
                count("SELECT count(*) FROM agent_run_items WHERE body = 'mark'"),
                count("SELECT count(*) FROM agent_run_raw WHERE text = 'mark'"),
            )
        };
        let mut run = record(1, "a");
        for id in ["1", "2", "3"] {
            run.apply(say(id, "one"), 1);
        }
        run.keep_raw("first\n");
        history.save(&project, &run).await.expect("save");
        let mark =
            "UPDATE agent_run_items SET body = 'mark'; UPDATE agent_run_raw SET text = 'mark'";
        database.open().expect("open").execute_batch(mark).expect("mark");

        run.apply(say("2", " more"), 2);
        run.keep_raw("second\n");
        history.save(&project, &run).await.expect("save");
        assert_eq!(marked(), (2, 1));

        // The end leaves nothing to chance.
        run.end(AgentRunStatus::Completed, None, 3);
        history.save(&project, &run).await.expect("save");
        assert_eq!(marked(), (0, 0));
        let found = history.find(&project, run.snapshot.id()).await.expect("find");
        assert_eq!(found.expect("run").raw, "first\nsecond\n");
        history.forget(&project, &owner("a")).await.expect("forget");
        let conn = database.open().expect("open");
        let left = "SELECT (SELECT count(*) FROM agent_run_items)
            + (SELECT count(*) FROM agent_run_raw)";
        assert_eq!(conn.query_row(left, [], |row| row.get::<_, u32>(0)), Ok(0));
    }

    #[tokio::test]
    async fn a_long_output_loses_its_beginning_in_the_database_too() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let history = SqliteAgentRunHistory::new(database.clone());
        let project = ProjectId::new("p").expect("id");
        let mut run = record(1, "a");
        for part in 0..40 {
            run.keep_raw(&format!("{part} é {}\n", "x".repeat(40_000)));
            history.save(&project, &run).await.expect("save");
        }
        let kept = |sql: &str| -> u64 {
            database.open().expect("open").query_row(sql, [], |row| row.get(0)).expect("kept")
        };
        let bytes = kept("SELECT sum(length(CAST(text AS BLOB))) FROM agent_run_raw");
        assert!(bytes < 600 * 1024, "{bytes}");
        drop(history);
        let other = SqliteAgentRunHistory::new(database);
        let found = other.find(&project, run.snapshot.id()).await.expect("find").expect("run");
        assert!(run.raw.ends_with(&found.raw) && found.raw.len() > 200 * 1024);
    }

    #[tokio::test]
    async fn only_the_last_runs_of_a_card_stay() {
        let dir = tempfile::tempdir().expect("temp");
        let history = SqliteAgentRunHistory::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p").expect("id");
        let ended = |id, card| {
            let mut run = record(id, card);
            run.end(AgentRunStatus::Completed, None, id);
            run
        };
        history.save(&project, &ended(0, "other")).await.expect("save");
        for id in 0..30 + 2 {
            history.save(&project, &ended(id, "a")).await.expect("save");
        }
        let count = async |card: &str| history.list(&project, &owner(card)).await.expect("list");
        let runs = count("a").await;
        assert_eq!(runs.len(), 30);
        assert_eq!(runs[0].snapshot.started_at_unix_ms(), 30 + 1);
        assert_eq!(count("other").await.len(), 1);
        let last = history.last_of_cards(&project).await.expect("last");
        let started: Vec<_> = last.iter().map(|run| run.snapshot.started_at_unix_ms()).collect();
        assert_eq!(started, [30 + 1, 0]);
    }

    #[tokio::test]
    async fn a_run_whose_app_closed_in_the_middle_comes_back() {
        let dir = tempfile::tempdir().expect("temp");
        let open = || SqliteAgentRunHistory::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p").expect("id");
        let (closed, other) = (open(), open());
        let mut run = record(1, "a");
        let kind = AgentItemKind::Command { command: "ls".to_owned(), exit_code: None };
        run.apply(AgentOutputChange::Started { id: "1".to_owned(), parent_id: None, kind }, 5);
        closed.save(&project, &run).await.expect("save");

        // While it happens it did not end, whoever asks.
        for history in [&closed, &other] {
            assert!(history.list(&project, &owner("a")).await.expect("list").is_empty());
            assert_eq!(history.find(&project, run.snapshot.id()).await.expect("find"), None);
        }
        drop(closed);
        let listed = other.list(&project, &owner("a")).await.expect("list");
        assert_eq!(listed[0].failure.as_ref().expect("failure").code, "agent_run.interrupted");
        let found = other.find(&project, run.snapshot.id()).await.expect("find").expect("run");
        assert_eq!(found.snapshot.status(), AgentRunStatus::Failed);
        assert_eq!(found.snapshot.finished_at_unix_ms(), Some(5));
        assert_eq!(found.log.items[0].state, AgentItemState::Interrupted);
    }
}
