//! [`SqliteKnowledgeIndex`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use application::knowledge::ports::{IndexedKnowledge, KnowledgeIndex, KnowledgeKey};
use application::shared::ports::PortError;
use domain::{KnowledgeHit, KnowledgePiece, KnowledgeSource, ProjectId, SearchWords};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};

use crate::shared::safe_project_path::{create_parent_dirs, guard_persistence_file_path};

/// Beside the database of the app. It only has copies, so it can be deleted at any time.
const FILE: &str = "knowledge-index.db";
/// A file with another version is made again.
const VERSION: u32 = 1;
const PATIENCE: Duration = Duration::from_secs(10);
/// Words that count for the relevance: a long request does not make everything matter less.
const COUNTED_WORDS: usize = 5;

/// Finds words with FTS5.
pub struct SqliteKnowledgeIndex {
    path: PathBuf,
}

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("{FILE}: {error}"))
}

fn open(path: &Path) -> Result<Connection, PortError> {
    guard_persistence_file_path(path, "knowledge index")?;
    create_parent_dirs(path)?;
    let mut conn = Connection::open(path).map_err(|e| failed(&e))?;
    prepare(&mut conn).map_err(|e| failed(&e))?;
    Ok(conn)
}

fn prepare(conn: &mut Connection) -> rusqlite::Result<()> {
    conn.busy_timeout(PATIENCE)?;
    let version =
        |conn: &Connection| conn.query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0));
    if version(conn)? == VERSION {
        return Ok(());
    }
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
    let own = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    // Another process may have made it in the meantime.
    if version(&own)? != VERSION {
        own.execute_batch(
            "DROP TABLE IF EXISTS words; DROP TABLE IF EXISTS pieces; DROP TABLE IF EXISTS sources;",
        )?;
        own.execute_batch(include_str!("index.sql"))?;
        own.pragma_update(None, "user_version", VERSION)?;
    }
    own.commit()
}

impl SqliteKnowledgeIndex {
    /// Uses a file of the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE) }
    }

    async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, PortError> {
        let path = self.path.clone();
        tokio::task::spawn_blocking(move || work(&mut open(&path)?).map_err(|e| failed(&e)))
            .await
            .map_err(|e| PortError::Repository(format!("{FILE}: {e}")))?
    }
}

fn change(
    conn: &mut Connection,
    project: &str,
    gone: &[KnowledgeKey],
    new: Vec<IndexedKnowledge>,
) -> rusqlite::Result<()> {
    let own = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for (source, place) in gone.iter().chain(new.iter().map(|own| &own.key)) {
        let key = params![project, source.as_str(), place];
        for table in ["pieces", "sources"] {
            own.prepare_cached(&format!(
                "DELETE FROM {table} WHERE project_id = ?1 AND source = ?2 AND place = ?3"
            ))?
            .execute(key)?;
        }
    }
    for IndexedKnowledge { key: (source, place), stamp, parts } in new {
        own.prepare_cached("INSERT INTO sources VALUES (?1, ?2, ?3, ?4)")?.execute(params![
            project,
            source.as_str(),
            place,
            stamp
        ])?;
        for (heading, body) in parts {
            own.prepare_cached(
                "INSERT INTO pieces (project_id, source, place, heading, body)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?
            .execute(params![project, source.as_str(), place, heading, body])?;
        }
    }
    own.commit()
}

/// How rare each word is in what the project knows. One that is nowhere counts as the rarest, so a
/// request about something else does not match by its common words.
fn weights(conn: &Connection, project: &str, words: &[String]) -> rusqlite::Result<Vec<f64>> {
    let all: u32 = conn
        .query_row("SELECT count(*) FROM pieces WHERE project_id = ?1", [project], |row| row.get(0))
        .optional()?
        .unwrap_or_default();
    let mut count = conn.prepare(
        "SELECT count(*) FROM words JOIN pieces ON pieces.id = words.rowid
         WHERE words MATCH ?1 AND pieces.project_id = ?2",
    )?;
    let mut weigh = |word: &String| {
        let there: u32 = count.query_row(params![quoted(word), project], |row| row.get(0))?;
        Ok((f64::from(all) / f64::from(there.max(1))).ln_1p())
    };
    words.iter().map(&mut weigh).collect()
}

/// The words only have letters and digits.
fn quoted(word: &str) -> String {
    format!("\"{word}\"*")
}

fn search(
    conn: &Connection,
    project: &str,
    words: &SearchWords,
    most: usize,
) -> rusqlite::Result<Vec<KnowledgeHit>> {
    let own = words.as_slice();
    if own.is_empty() {
        return Ok(Vec::new());
    }
    let weights = weights(conn, project, own)?;
    let mut rarest = weights.clone();
    rarest.sort_by(|one, two| two.total_cmp(one));
    let whole: f64 = rarest.iter().take(COUNTED_WORDS).sum();
    let mut find = conn.prepare(
        "SELECT source, place, pieces.heading, pieces.body FROM words
         JOIN pieces ON pieces.id = words.rowid
         WHERE words MATCH ?1 AND pieces.project_id = ?2
         ORDER BY bm25(words, 2.0, 1.0) LIMIT ?3",
    )?;
    let any = own.iter().map(|word| quoted(word)).collect::<Vec<_>>().join(" OR ");
    let most = i64::try_from(most).unwrap_or(i64::MAX);
    let rows = find.query_map(params![any, project, most], |row| {
        Ok((row.get::<_, String>(0)?, row.get(1)?, row.get::<_, String>(2)?, row.get(3)?))
    })?;
    let mut hits = Vec::new();
    for row in rows {
        let (source, place, heading, text): (_, _, _, String) = row?;
        let Ok(source) = KnowledgeSource::parse(&source) else { continue };
        let found = words.found_in(&format!("{heading}\n{text}"));
        let has: f64 =
            found.iter().zip(&weights).filter(|(own, _)| **own).map(|(_, weight)| weight).sum();
        hits.push(KnowledgeHit {
            matched: found.iter().filter(|own| **own).count(),
            relevance: if whole > 0.0 { (has / whole).min(1.0) } else { 0.0 },
            piece: KnowledgePiece { source, place, heading, text },
        });
    }
    hits.sort_by(|one, two| two.relevance.total_cmp(&one.relevance));
    Ok(hits)
}

#[async_trait::async_trait]
impl KnowledgeIndex for SqliteKnowledgeIndex {
    async fn stamps(
        &self,
        project_id: &ProjectId,
    ) -> Result<HashMap<KnowledgeKey, String>, PortError> {
        let project = project_id.as_str().to_owned();
        let rows = self
            .run(move |conn| {
                let sql = "SELECT source, place, stamp FROM sources WHERE project_id = ?1";
                let mut own = conn.prepare(sql)?;
                let rows = own.query_map([project], |row| {
                    Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?))
                })?;
                rows.collect::<rusqlite::Result<Vec<_>>>()
            })
            .await?;
        let own = rows.into_iter().filter_map(|(source, place, stamp)| {
            Some(((KnowledgeSource::parse(&source).ok()?, place), stamp))
        });
        Ok(own.collect())
    }

    async fn change(
        &self,
        project_id: &ProjectId,
        gone: Vec<KnowledgeKey>,
        new: Vec<IndexedKnowledge>,
    ) -> Result<(), PortError> {
        let project = project_id.as_str().to_owned();
        self.run(move |conn| change(conn, &project, &gone, new)).await
    }

    async fn search(
        &self,
        project_id: &ProjectId,
        words: &SearchWords,
        most: usize,
    ) -> Result<Vec<KnowledgeHit>, PortError> {
        let (project, words) = (project_id.as_str().to_owned(), words.clone());
        self.run(move |conn| search(conn, &project, &words, most)).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory(id: &str, text: &str) -> IndexedKnowledge {
        IndexedKnowledge {
            key: (KnowledgeSource::Memory, id.to_owned()),
            stamp: text.len().to_string(),
            parts: vec![(String::new(), text.to_owned())],
        }
    }

    #[tokio::test]
    async fn it_finds_what_matters_and_forgets_what_is_gone() {
        let dir = tempfile::tempdir().expect("dir");
        let index = SqliteKnowledgeIndex::new(dir.path());
        let (one, other) = (ProjectId::new("a").expect("id"), ProjectId::new("b").expect("id"));
        let new = vec![
            memory("refund", "O estorno só é aceito até 90 dias depois da captura."),
            memory("tests", "Rode os testes da tela com pnpm test."),
            memory("night", "O banco de testes apaga tudo de madrugada."),
        ];
        index.change(&one, vec![], new).await.expect("change");
        index.change(&other, vec![], vec![memory("x", "estornos")]).await.expect("change");

        let find = async |text: &str| {
            let hits = index.search(&one, &SearchWords::of(text), 9).await.expect("search");
            hits.into_iter().map(|own| (own.piece.place, own.matched)).collect::<Vec<_>>()
        };
        let refund = ("refund".to_owned(), 2);
        assert_eq!(find("Estornar uma captura antiga").await[0], refund);
        assert!(find("nada disso existe").await.is_empty());
        assert_eq!(find("testes").await.len(), 2);
        let relevance = async |text: &str| {
            let hits = index.search(&one, &SearchWords::of(text), 9).await.expect("search");
            hits[0].relevance
        };
        assert!(relevance("estorno captura").await > 0.99);
        assert!(relevance("estorno captura boleto cliente fatura").await < 0.5);

        let changed = memory("tests", "Rode com cargo.");
        let gone = vec![(KnowledgeSource::Memory, "night".to_owned())];
        index.change(&one, gone, vec![changed]).await.expect("change");
        assert!(find("testes madrugada").await.is_empty());
        assert_eq!(find("cargo").await.len(), 1);
        assert_eq!(index.stamps(&one).await.expect("stamps").len(), 2);
    }

    #[tokio::test]
    async fn a_file_of_another_version_is_made_again() {
        let dir = tempfile::tempdir().expect("dir");
        let conn = Connection::open(dir.path().join(FILE)).expect("open");
        conn.execute_batch("CREATE TABLE pieces (x); PRAGMA user_version = 9").expect("old");
        drop(conn);
        let index = SqliteKnowledgeIndex::new(dir.path());
        let project = ProjectId::new("a").expect("id");
        assert!(index.stamps(&project).await.expect("stamps").is_empty());
    }
}
