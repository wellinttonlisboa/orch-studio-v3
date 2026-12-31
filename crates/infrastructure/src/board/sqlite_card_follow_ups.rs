//! [`SqliteCardFollowUps`].

use application::board::ports::CardFollowUps;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CardFollowUp, CardId, ProjectId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::shared::database::Database;

/// Follow-ups of a card, in the database of this machine.
pub struct SqliteCardFollowUps {
    database: Database,
}

impl SqliteCardFollowUps {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let failed = |e| PortError::Repository(format!("card follow-ups: {e}"));
        self.database.run(move |conn| work(conn).map_err(failed)).await
    }
}

type Row = (String, String, String, String, Option<String>, Option<String>);

fn read_row(row: Row) -> Option<CardFollowUp> {
    let (id, card_id, content, provider, model_id, reasoning_effort) = row;
    let card_id = CardId::new(card_id).ok()?;
    CardFollowUp::new(id, card_id, &content, provider, model_id, reasoning_effort).ok()
}

#[async_trait]
impl CardFollowUps for SqliteCardFollowUps {
    async fn of(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<CardFollowUp>, PortError> {
        let (project_id, card_id) = (project_id.as_str().to_owned(), card_id.as_str().to_owned());
        let rows: Vec<Row> = self
            .run(move |conn| {
                conn.prepare(
                    "SELECT id, card_id, content, provider, model_id, reasoning_effort
                     FROM card_follow_ups
                     WHERE project_id = ?1 AND card_id = ?2 ORDER BY place",
                )?
                .query_map(params![project_id, card_id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                    ))
                })?
                .collect()
            })
            .await?;
        Ok(rows.into_iter().filter_map(read_row).collect())
    }

    async fn add(&self, project_id: &ProjectId, follow_up: &CardFollowUp) -> Result<(), PortError> {
        let (project_id, follow_up) = (project_id.as_str().to_owned(), follow_up.clone());
        self.run(move |conn| {
            conn.execute(
                "INSERT INTO card_follow_ups
                 (id, project_id, card_id, place, provider, model_id, reasoning_effort, content)
                 VALUES (?1, ?2, ?3, (SELECT COALESCE(MAX(place), 0) + 1 FROM card_follow_ups
                     WHERE project_id = ?2 AND card_id = ?3), ?4, ?5, ?6, ?7)",
                params![
                    follow_up.id(),
                    project_id,
                    follow_up.card_id().as_str(),
                    follow_up.provider_slug(),
                    follow_up.model_id(),
                    follow_up.reasoning_effort(),
                    follow_up.content(),
                ],
            )
            .map(drop)
        })
        .await
    }

    async fn rewrite(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
        content: &str,
    ) -> Result<bool, PortError> {
        let own = [project_id.as_str(), card_id.as_str(), id, content].map(str::to_owned);
        self.run(move |conn| {
            let sql = "UPDATE card_follow_ups SET content = ?4
                       WHERE project_id = ?1 AND card_id = ?2 AND id = ?3";
            Ok(conn.execute(sql, own)? > 0)
        })
        .await
    }

    async fn remove(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
    ) -> Result<bool, PortError> {
        let own = [project_id.as_str(), card_id.as_str(), id].map(str::to_owned);
        self.run(move |conn| {
            let sql = "DELETE FROM card_follow_ups
                       WHERE project_id = ?1 AND card_id = ?2 AND id = ?3";
            Ok(conn.execute(sql, own)? > 0)
        })
        .await
    }

    async fn take_next(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardFollowUp>, PortError> {
        let (project_id, card_id) = (project_id.as_str().to_owned(), card_id.as_str().to_owned());
        let row: Option<Row> = self
            .run(move |conn| {
                let all = conn.unchecked_transaction()?;
                let found: Option<Row> = all
                    .query_row(
                        "SELECT id, card_id, content, provider, model_id, reasoning_effort
                         FROM card_follow_ups
                         WHERE project_id = ?1 AND card_id = ?2 ORDER BY place LIMIT 1",
                        params![project_id, card_id],
                        |row| {
                            Ok((
                                row.get(0)?,
                                row.get(1)?,
                                row.get(2)?,
                                row.get(3)?,
                                row.get(4)?,
                                row.get(5)?,
                            ))
                        },
                    )
                    .optional()?;
                if let Some((id, ..)) = &found {
                    all.execute("DELETE FROM card_follow_ups WHERE id = ?1", [id])?;
                }
                all.commit()?;
                Ok(found)
            })
            .await?;
        Ok(row.and_then(read_row))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn keeps_order_and_takes_the_first() {
        let dir = tempdir().expect("dir");
        let queue = SqliteCardFollowUps::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p1").expect("id");
        let card = CardId::new("c1").expect("id");
        let first =
            CardFollowUp::new("f1".into(), card.clone(), "one", "claude".into(), None, None)
                .expect("first");
        let second =
            CardFollowUp::new("f2".into(), card.clone(), "two", "claude".into(), None, None)
                .expect("second");
        queue.add(&project, &first).await.expect("add");
        queue.add(&project, &second).await.expect("add");
        let listed = queue.of(&project, &card).await.expect("list");
        assert_eq!(listed.iter().map(CardFollowUp::content).collect::<Vec<_>>(), ["one", "two"]);
        let taken = queue.take_next(&project, &card).await.expect("take").expect("first");
        assert_eq!(taken.content(), "one");
        let left = queue.of(&project, &card).await.expect("list");
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].content(), "two");
    }
}
