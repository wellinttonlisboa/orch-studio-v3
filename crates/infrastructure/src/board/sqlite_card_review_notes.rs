//! [`SqliteCardReviewNotes`].

use application::board::ports::CardReviewNotes;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CardId, CardReviewNote, ProjectId};
use rusqlite::{Connection, params};

use crate::shared::database::Database;

/// Inline review notes of a card, in the database of this machine.
pub struct SqliteCardReviewNotes {
    database: Database,
}

impl SqliteCardReviewNotes {
    /// Works on the database of this machine.
    #[must_use]
    pub const fn new(database: Database) -> Self {
        Self { database }
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let failed = |e| PortError::Repository(format!("card review notes: {e}"));
        self.database.run(move |conn| work(conn).map_err(failed)).await
    }
}

type Row = (String, String, String, i64, String, i64);

fn read_row(row: Row) -> Option<CardReviewNote> {
    let (id, card_id, path, line, content, resolved) = row;
    let card_id = CardId::new(card_id).ok()?;
    let line = u32::try_from(line).ok()?;
    CardReviewNote::new(id, card_id, &path, line, &content, resolved != 0).ok()
}

#[async_trait]
impl CardReviewNotes for SqliteCardReviewNotes {
    async fn of(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Vec<CardReviewNote>, PortError> {
        let (project_id, card_id) = (project_id.as_str().to_owned(), card_id.as_str().to_owned());
        let rows: Vec<Row> = self
            .run(move |conn| {
                conn.prepare(
                    "SELECT id, card_id, path, line, content, resolved
                     FROM card_review_notes
                     WHERE project_id = ?1 AND card_id = ?2
                     ORDER BY rowid",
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

    async fn add(&self, project_id: &ProjectId, note: &CardReviewNote) -> Result<(), PortError> {
        let (project_id, note) = (project_id.as_str().to_owned(), note.clone());
        self.run(move |conn| {
            conn.execute(
                "INSERT INTO card_review_notes
                 (id, project_id, card_id, path, line, content, resolved)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    note.id(),
                    project_id,
                    note.card_id().as_str(),
                    note.path(),
                    i64::from(note.line()),
                    note.content(),
                    i64::from(note.resolved()),
                ],
            )
            .map(drop)
        })
        .await
    }

    async fn resolve(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        id: &str,
    ) -> Result<bool, PortError> {
        let own = [project_id.as_str(), card_id.as_str(), id].map(str::to_owned);
        self.run(move |conn| {
            let sql = "UPDATE card_review_notes SET resolved = 1
                       WHERE project_id = ?1 AND card_id = ?2 AND id = ?3";
            Ok(conn.execute(sql, own)? > 0)
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn keeps_notes_and_marks_one_resolved() {
        let dir = tempdir().expect("dir");
        let notes = SqliteCardReviewNotes::new(Database::in_dir(dir.path()));
        let project = ProjectId::new("p1").expect("id");
        let card = CardId::new("c1").expect("id");
        let own = CardReviewNote::new(
            "n1".into(),
            card.clone(),
            "src/PixRetryPolicy.java",
            36,
            "Add unit test for attempt = 0",
            false,
        )
        .expect("note");
        notes.add(&project, &own).await.expect("add");
        let listed = notes.of(&project, &card).await.expect("list");
        assert_eq!(listed.len(), 1);
        assert!(!listed[0].resolved());
        assert!(notes.resolve(&project, &card, "n1").await.expect("resolve"));
        let listed = notes.of(&project, &card).await.expect("list");
        assert!(listed[0].resolved());
    }
}
