//! [`Records`].

use std::marker::PhantomData;

use orch_application::shared::ports::PortError;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use serde::de::DeserializeOwned;
use tracing::warn;

use super::database_file::Database;

/// Records of one kind, each kept as a document under a scope (a project, or empty) and an id.
/// For what is only read whole; what is searched or added up has a table of its own.
pub struct Records<T> {
    database: Database,
    kind: &'static str,
    record: PhantomData<fn() -> T>,
}

impl<T: Serialize + DeserializeOwned + Send + Sync + 'static> Records<T> {
    /// Records of a kind.
    #[must_use]
    pub const fn new(database: Database, kind: &'static str) -> Self {
        Self { database, kind, record: PhantomData }
    }

    /// Records of a scope, first saved first. One that cannot be read is skipped, never lost.
    pub async fn all(&self, scope: &str) -> Result<Vec<T>, PortError> {
        let (kind, scope) = (self.kind, scope.to_owned());
        let rows = self
            .database
            .run(move |conn| {
                let mut found = conn
                    .prepare("SELECT id, body FROM records WHERE kind = ?1 AND scope = ?2 ORDER BY rowid")
                    .map_err(|e| failed(kind, &e))?;
                let rows = found
                    .query_map(params![kind, scope], |row| Ok((row.get(0)?, row.get(1)?)))
                    .and_then(Iterator::collect::<Result<Vec<(String, String)>, _>>);
                rows.map_err(|e| failed(kind, &e))
            })
            .await?;
        let read = rows.into_iter().filter_map(|(id, body)| match serde_json::from_str(&body) {
            Ok(record) => Some(record),
            Err(error) => {
                warn!(kind, id, %error, "skip unreadable record");
                None
            }
        });
        Ok(read.collect())
    }

    /// One record of a scope.
    pub async fn find(&self, scope: &str, id: &str) -> Result<Option<T>, PortError> {
        self.first("scope = ?2 AND id = ?3", scope, id).await
    }

    /// One record whatever its scope, for ids that are unique by themselves.
    pub async fn find_anywhere(&self, id: &str) -> Result<Option<T>, PortError> {
        self.first("?2 = '' AND id = ?3", "", id).await
    }

    async fn first(
        &self,
        filter: &'static str,
        scope: &str,
        id: &str,
    ) -> Result<Option<T>, PortError> {
        let (kind, scope, id) = (self.kind, scope.to_owned(), id.to_owned());
        let body: Option<String> = self
            .database
            .run(move |conn| {
                let sql = format!("SELECT body FROM records WHERE kind = ?1 AND {filter}");
                conn.query_row(&sql, params![kind, scope, id], |row| row.get(0))
                    .optional()
                    .map_err(|e| failed(kind, &e))
            })
            .await?;
        body.map(|body| serde_json::from_str(&body)).transpose().map_err(|e| failed(self.kind, &e))
    }

    /// Adds or replaces a record.
    pub async fn save(&self, scope: &str, id: &str, record: &T) -> Result<(), PortError> {
        let (kind, scope, id) = (self.kind, scope.to_owned(), id.to_owned());
        let body = serde_json::to_string(record).map_err(|e| failed(kind, &e))?;
        self.database.run(move |conn| put(conn, kind, &scope, &id, &body)).await
    }

    /// Removes a record and tells whether it was there.
    pub async fn delete(&self, scope: &str, id: &str) -> Result<bool, PortError> {
        let (kind, scope, id) = (self.kind, scope.to_owned(), id.to_owned());
        self.database
            .run(move |conn| {
                let sql = "DELETE FROM records WHERE kind = ?1 AND scope = ?2 AND id = ?3";
                conn.execute(sql, params![kind, scope, id])
                    .map(|rows| rows > 0)
                    .map_err(|e| failed(kind, &e))
            })
            .await
    }
}

/// Adds or replaces the document of a record.
pub(super) fn put(
    conn: &Connection,
    kind: &str,
    scope: &str,
    id: &str,
    body: &str,
) -> Result<(), PortError> {
    conn.execute(
        "INSERT INTO records (kind, scope, id, body) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT (kind, scope, id) DO UPDATE SET body = excluded.body",
        params![kind, scope, id, body],
    )
    .map(|_| ())
    .map_err(|e| failed(kind, &e))
}

fn failed(kind: &str, error: &impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("{kind}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{Database, Records};

    #[tokio::test]
    async fn records_stay_in_their_scope_and_in_order() {
        let dir = tempfile::tempdir().expect("temp");
        let notes: Records<String> = Records::new(Database::in_dir(dir.path()), "note");
        for (scope, id, text) in [("a", "2", "two"), ("a", "1", "one"), ("b", "3", "other")] {
            notes.save(scope, id, &text.to_owned()).await.expect("save");
        }
        notes.save("a", "2", &"changed".to_owned()).await.expect("replace");
        assert_eq!(notes.all("a").await.expect("all"), ["changed", "one"]);
        assert_eq!(notes.find("a", "3").await.expect("find"), None);
        assert_eq!(notes.find_anywhere("3").await.expect("find").as_deref(), Some("other"));
        assert!(notes.delete("a", "2").await.expect("delete"));
        assert!(!notes.delete("a", "2").await.expect("delete"));
    }

    #[tokio::test]
    async fn an_unreadable_record_does_not_hide_the_others() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let texts: Records<String> = Records::new(database.clone(), "note");
        texts.save("", "text", &"words".to_owned()).await.expect("save");
        let numbers: Records<u32> = Records::new(database, "note");
        numbers.save("", "number", &7).await.expect("save");
        assert_eq!(numbers.all("").await.expect("all"), [7]);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn writers_at_the_same_time_lose_nothing() {
        let dir = tempfile::tempdir().expect("temp");
        let mut writers = tokio::task::JoinSet::new();
        for id in 0..24_u32 {
            let numbers: Records<u32> = Records::new(Database::in_dir(dir.path()), "number");
            writers.spawn(async move { numbers.save("", &id.to_string(), &id).await });
        }
        while let Some(writer) = writers.join_next().await {
            writer.expect("writer").expect("save");
        }
        let numbers: Records<u32> = Records::new(Database::in_dir(dir.path()), "number");
        assert_eq!(numbers.all("").await.expect("all").len(), 24);
    }
}
