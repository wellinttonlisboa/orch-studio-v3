//! SQLite [`AgentRunHistory`].

use application::board::AgentRunSummary;
use application::board::ports::AgentRunHistory;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentRunId, AgentRunRecord, CardId, ProjectId};
use rusqlite::{OptionalExtension, params};
use tracing::warn;

use super::stored_agent_run::{StoredSummary, StoredWork};
use crate::shared::database::Database;

/// Runs kept for each card. A run may take a few hundred kilobytes.
const KEPT: u32 = 30;

/// The last runs of each card, on this machine.
pub struct SqliteAgentRunHistory {
    database: Database,
}

impl SqliteAgentRunHistory {
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }
}

fn failed(error: &impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("agent runs: {error}"))
}

#[async_trait]
impl AgentRunHistory for SqliteAgentRunHistory {
    async fn save(&self, project_id: &ProjectId, record: &AgentRunRecord) -> Result<(), PortError> {
        let run = &record.snapshot;
        let (id, card) = (run.id().as_str().to_owned(), run.card_id().as_str().to_owned());
        let project = project_id.as_str().to_owned();
        let started = i64::try_from(run.started_at_unix_ms()).unwrap_or(i64::MAX);
        let summary = StoredSummary::new(AgentRunSummary::from(record));
        let summary = serde_json::to_string(&summary).map_err(|e| failed(&e))?;
        let body = serde_json::to_string(&StoredWork::new(record)).map_err(|e| failed(&e))?;
        self.database
            .run(move |conn| {
                conn.execute(
                    "INSERT OR REPLACE INTO agent_runs
                     (id, project_id, card_id, started_at_unix_ms, summary, body)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![id, project, card, started, summary, body],
                )
                .map_err(|e| failed(&e))?;
                conn.execute(
                    "DELETE FROM agent_runs WHERE id IN (
                        SELECT id FROM agent_runs WHERE project_id = ?1 AND card_id = ?2
                        ORDER BY started_at_unix_ms DESC LIMIT -1 OFFSET ?3)",
                    params![project, card, KEPT],
                )
                .map(|_| ())
                .map_err(|e| failed(&e))
            })
            .await
    }

    async fn find(
        &self,
        project_id: &ProjectId,
        run_id: &AgentRunId,
    ) -> Result<Option<AgentRunRecord>, PortError> {
        let (project, id) = (project_id.as_str().to_owned(), run_id.as_str().to_owned());
        let row: Option<(String, String)> = self
            .database
            .run(move |conn| {
                conn.query_row(
                    "SELECT summary, body FROM agent_runs WHERE project_id = ?1 AND id = ?2",
                    params![project, id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|e| failed(&e))
            })
            .await?;
        let Some((summary, body)) = row else { return Ok(None) };
        let summary: StoredSummary = serde_json::from_str(&summary).map_err(|e| failed(&e))?;
        let work: StoredWork = serde_json::from_str(&body).map_err(|e| failed(&e))?;
        Ok(summary.restore().map(|summary| work.restore(summary)))
    }

    async fn list_for_card(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<AgentRunSummary>, PortError> {
        let (project, card) = (project_id.as_str().to_owned(), card_id.as_str().to_owned());
        let rows = self
            .database
            .run(move |conn| {
                let mut found = conn
                    .prepare(
                        "SELECT summary FROM agent_runs WHERE project_id = ?1 AND card_id = ?2
                         ORDER BY started_at_unix_ms DESC",
                    )
                    .map_err(|e| failed(&e))?;
                found
                    .query_map(params![project, card], |row| row.get(0))
                    .and_then(Iterator::collect::<Result<Vec<String>, _>>)
                    .map_err(|e| failed(&e))
            })
            .await?;
        let read = rows.iter().filter_map(|summary| {
            let read = serde_json::from_str::<StoredSummary>(summary);
            read.inspect_err(|error| warn!(%error, "skip unreadable run")).ok()?.restore()
        });
        Ok(read.collect())
    }
}

#[cfg(test)]
mod tests {
    use domain::{
        AgentAsk, AgentItemKind, AgentItemState, AgentOutputChange, AgentRequestAnswer,
        AgentRunFailure, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus, AgentUsage,
        AskedOption, AskedQuestion, CardStage, FileChange, FileChangeKind, PlanStep, PlanStepState,
        QuestionAnswer, RunAllowance, UsageLimit,
    };

    use super::*;

    fn record(id: u64, card: &str) -> AgentRunRecord {
        AgentRunRecord::new(AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new(format!("run-{card}-{id}")).expect("id"),
            card_id: CardId::new(card).expect("id"),
            stage: CardStage::Implement,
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
        let listed = history.list_for_card(&project, &CardId::new("a").expect("id")).await;
        assert_eq!(listed.expect("list")[0].changed_files, 1);
    }

    #[tokio::test]
    async fn only_the_last_runs_of_a_card_stay() {
        let dir = tempfile::tempdir().expect("temp");
        let history = SqliteAgentRunHistory::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p").expect("id");
        history.save(&project, &record(0, "other")).await.expect("save");
        for id in 0..u64::from(KEPT) + 2 {
            history.save(&project, &record(id, "a")).await.expect("save");
        }
        let count = async |card: &str| {
            let card = CardId::new(card).expect("id");
            history.list_for_card(&project, &card).await.expect("list")
        };
        let runs = count("a").await;
        assert_eq!(runs.len(), KEPT as usize);
        assert_eq!(runs[0].snapshot.started_at_unix_ms(), u64::from(KEPT) + 1);
        assert_eq!(count("other").await.len(), 1);
    }
}
