//! [`SqliteKnowledgeIndex`].

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use application::knowledge::ports::{
    IndexedKnowledge, KnowledgeIndex, KnowledgeKey, NearPieces, UnreadPiece,
};
use application::shared::ports::PortError;
use base64::Engine as _;
use domain::{
    KnowledgeHit, KnowledgePiece, KnowledgeSource, ProjectId, SearchWords, Spread, SubjectReader,
};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use crate::shared::safe_project_path::{create_parent_dirs, guard_persistence_file_path};

/// Beside the database of the app. It only has copies, so it can be deleted at any time.
const FILE: &str = "knowledge-index.db";
/// A file with another version is made again.
const VERSION: u32 = 3;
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
            "DROP TABLE IF EXISTS words; DROP TABLE IF EXISTS pieces;
             DROP TABLE IF EXISTS sources; DROP TABLE IF EXISTS subjects;
             DROP TABLE IF EXISTS others; DROP TABLE IF EXISTS other_words;",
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

fn mark_of(heading: &str, body: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(heading);
    hasher.update([0]);
    hasher.update(body);
    base64::engine::general_purpose::STANDARD_NO_PAD.encode(hasher.finalize())
}

fn unread(
    conn: &Connection,
    project: &str,
    reader: &str,
    most: usize,
) -> rusqlite::Result<Vec<UnreadPiece>> {
    // Memories first: there are few, and a person wrote them.
    let mut find = conn.prepare(
        "SELECT mark, heading, body FROM pieces
         WHERE project_id = ?1
           AND NOT EXISTS (SELECT 1 FROM subjects WHERE mark = pieces.mark AND reader = ?2)
         GROUP BY mark ORDER BY max(source = 'memory') DESC, min(id) LIMIT ?3",
    )?;
    let most = i64::try_from(most).unwrap_or(i64::MAX);
    let rows = find.query_map(params![project, reader, most], |row| {
        let (heading, body): (String, String) = (row.get(1)?, row.get(2)?);
        let text = if heading.is_empty() { body } else { format!("{heading}\n{body}") };
        Ok(UnreadPiece { mark: row.get(0)?, text })
    })?;
    rows.collect()
}

fn progress(conn: &Connection, project: &str, reader: &str) -> rusqlite::Result<(u32, u32)> {
    conn.query_row(
        "SELECT count(subjects.mark), count(*) FROM pieces
         LEFT JOIN subjects ON subjects.mark = pieces.mark AND subjects.reader = ?2
         WHERE project_id = ?1",
        [project, reader],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// How near two lines of numbers with length 1 are. Zero for lines of different models.
fn nearness(kept: &[u8], subject: &[f32]) -> f32 {
    let (kept, _) = kept.as_chunks::<4>();
    if kept.len() != subject.len() {
        return 0.0;
    }
    kept.iter().zip(subject).map(|(one, two)| f32::from_le_bytes(*one) * two).sum()
}

/// Every piece is compared. Twenty thousand of them take less than 20 ms.
#[allow(clippy::cast_precision_loss)]
fn near(
    conn: &Connection,
    project: &str,
    reader: &str,
    subject: &[f32],
    most: usize,
) -> rusqlite::Result<NearPieces> {
    let mut find = conn.prepare(
        "SELECT id, numbers FROM pieces JOIN subjects ON subjects.mark = pieces.mark
         WHERE project_id = ?1 AND reader = ?2",
    )?;
    let mut rows = find.query([project, reader])?;
    let mut all: Vec<(i64, f32)> = Vec::new();
    while let Some(row) = rows.next()? {
        all.push((row.get(0)?, nearness(row.get_ref(1)?.as_blob()?, subject)));
    }
    let count = all.len();
    let size = count.max(1) as f32;
    let mean = all.iter().map(|(_, own)| own / size).sum::<f32>();
    let deviation = all.iter().map(|(_, own)| (own - mean).powi(2) / size).sum::<f32>().sqrt();
    all.sort_by(|(_, one), (_, two)| two.total_cmp(one));
    let mut read = conn.prepare("SELECT source, place, heading, body FROM pieces WHERE id = ?1")?;
    let mut nearest = Vec::new();
    for (id, own) in all.into_iter().take(most) {
        let (source, place, heading, text) = read.query_row([id], |row| {
            Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        if let Ok(source) = KnowledgeSource::parse(&source) {
            nearest.push((KnowledgePiece { source, place, heading, text }, own));
        }
    }
    Ok(NearPieces { nearest, among: Spread { count, mean, deviation } })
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
                "INSERT INTO pieces (project_id, source, place, heading, body, mark)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            )?
            .execute(params![
                project,
                source.as_str(),
                place,
                heading,
                body,
                mark_of(&heading, &body)
            ])?;
        }
    }
    for table in ["subjects", "other_words"] {
        let sql = format!("DELETE FROM {table} WHERE mark NOT IN (SELECT mark FROM pieces)");
        own.execute(&sql, [])?;
    }
    own.commit()
}

/// How rare each word is in what the project knows. One that is nowhere counts as the rarest, so a
/// request about something else does not match by its common words.
fn weights(
    conn: &Connection,
    project: &str,
    words: &[String],
    others: bool,
) -> rusqlite::Result<Vec<f64>> {
    let all: u32 = conn
        .query_row("SELECT count(*) FROM pieces WHERE project_id = ?1", [project], |row| row.get(0))
        .optional()?
        .unwrap_or_default();
    let mut count = conn.prepare(
        "SELECT count(*) FROM pieces WHERE project_id = ?2
           AND (id IN (SELECT rowid FROM words WHERE words MATCH ?1)
             OR (?3 AND mark IN (SELECT mark FROM others JOIN other_words ON id = others.rowid
                                 WHERE others MATCH ?1)))",
    )?;
    let mut weigh = |word: &String| {
        let there: u32 =
            count.query_row(params![quoted(word), project, others], |row| row.get(0))?;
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
    others: bool,
    most: usize,
) -> rusqlite::Result<Vec<KnowledgeHit>> {
    let own = words.as_slice();
    if own.is_empty() {
        return Ok(Vec::new());
    }
    let weights = weights(conn, project, own, others)?;
    let mut rarest = weights.clone();
    rarest.sort_by(|one, two| two.total_cmp(one));
    let whole: f64 = rarest.iter().take(COUNTED_WORDS).sum();
    // A part may come from both lists. What each one has in all of its words decides below.
    let mut find = conn.prepare(
        "WITH found (id) AS (
             SELECT * FROM (SELECT pieces.id FROM words JOIN pieces ON pieces.id = words.rowid
                 WHERE words MATCH ?1 AND project_id = ?2
                 ORDER BY bm25(words, 2.0, 1.0) LIMIT ?3)
             UNION
             SELECT * FROM (SELECT pieces.id FROM others
                 JOIN other_words ON other_words.id = others.rowid
                 JOIN pieces ON pieces.mark = other_words.mark
                 WHERE ?4 AND others MATCH ?1 AND project_id = ?2
                 ORDER BY bm25(others) LIMIT ?3)
         )
         SELECT source, place, heading, body, CASE WHEN ?4 THEN said END
         FROM found JOIN pieces USING (id) LEFT JOIN other_words USING (mark)",
    )?;
    let any = own.iter().map(|word| quoted(word)).collect::<Vec<_>>().join(" OR ");
    let rows = params![any, project, i64::try_from(most).unwrap_or(i64::MAX), others];
    let rows = find.query_map(rows, |row| {
        let said: Option<String> = row.get(4)?;
        Ok((row.get::<_, String>(0)?, row.get(1)?, row.get::<_, String>(2)?, row.get(3)?, said))
    })?;
    let mut hits = Vec::new();
    for row in rows {
        let (source, place, heading, text, said): (_, _, _, String, _) = row?;
        let Ok(source) = KnowledgeSource::parse(&source) else { continue };
        let mut found = words.found_in(&format!("{heading}\n{text}"));
        if let Some(said) = said {
            for (own, other) in found.iter_mut().zip(words.found_in(&said)) {
                *own |= other;
            }
        }
        let matched = found.iter().filter(|own| **own).count();
        let has: f64 =
            found.iter().zip(&weights).filter(|(own, _)| **own).map(|(_, weight)| weight).sum();
        hits.push(KnowledgeHit {
            matched,
            relevance: if whole > 0.0 { (has / whole).min(1.0) } else { 0.0 },
            same_subject: false,
            piece: KnowledgePiece { source, place, heading, text },
        });
    }
    hits.sort_by(|one, two| two.relevance.total_cmp(&one.relevance));
    hits.truncate(most);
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

    async fn empty_documents(&self, project_id: &ProjectId) -> Result<Vec<String>, PortError> {
        let project = project_id.as_str().to_owned();
        self.run(move |conn| {
            let mut own = conn.prepare(
                "SELECT place FROM sources WHERE project_id = ?1 AND source = 'document'
                   AND NOT EXISTS (SELECT 1 FROM pieces WHERE pieces.project_id = ?1
                       AND pieces.source = 'document' AND pieces.place = sources.place)
                 ORDER BY place",
            )?;
            own.query_map([project], |row| row.get(0))?.collect()
        })
        .await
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
        others: bool,
        most: usize,
    ) -> Result<Vec<KnowledgeHit>, PortError> {
        let (project, words) = (project_id.as_str().to_owned(), words.clone());
        self.run(move |conn| search(conn, &project, &words, others, most)).await
    }

    async fn unread(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
        most: usize,
    ) -> Result<Vec<UnreadPiece>, PortError> {
        let project = project_id.as_str().to_owned();
        self.run(move |conn| unread(conn, &project, reader.as_str(), most)).await
    }

    async fn keep_subjects(
        &self,
        reader: SubjectReader,
        subjects: Vec<(String, Vec<f32>)>,
    ) -> Result<(), PortError> {
        self.run(move |conn| {
            let own = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for (mark, numbers) in subjects {
                let bytes: Vec<u8> = numbers.iter().flat_map(|own| own.to_le_bytes()).collect();
                own.prepare_cached("INSERT OR REPLACE INTO subjects VALUES (?1, ?2, ?3)")?
                    .execute(params![mark, reader.as_str(), bytes])?;
            }
            own.commit()
        })
        .await
    }

    async fn keep_words(&self, words: Vec<(String, String)>) -> Result<(), PortError> {
        self.run(move |conn| {
            let own = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            for (mark, said) in words {
                own.execute("DELETE FROM other_words WHERE mark = ?1", [&mark])?;
                own.execute(
                    "INSERT INTO other_words (mark, said) VALUES (?1, ?2)",
                    [&mark, &said],
                )?;
                // It was read, although there are no numbers.
                own.execute(
                    "INSERT OR REPLACE INTO subjects VALUES (?1, ?2, x'')",
                    [&mark, SubjectReader::Cli.as_str()],
                )?;
            }
            own.commit()
        })
        .await
    }

    async fn progress(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
    ) -> Result<(u32, u32), PortError> {
        let project = project_id.as_str().to_owned();
        self.run(move |conn| progress(conn, &project, reader.as_str())).await
    }

    async fn near(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
        subject: Vec<f32>,
        most: usize,
    ) -> Result<NearPieces, PortError> {
        let project = project_id.as_str().to_owned();
        self.run(move |conn| near(conn, &project, reader.as_str(), &subject, most)).await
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
            let hits = index.search(&one, &SearchWords::of(text), false, 9).await.expect("search");
            hits.into_iter().map(|own| (own.piece.place, own.matched)).collect::<Vec<_>>()
        };
        let refund = ("refund".to_owned(), 2);
        assert_eq!(find("Estornar uma captura antiga").await[0], refund);
        assert!(find("nada disso existe").await.is_empty());
        assert_eq!(find("testes").await.len(), 2);
        let relevance = async |text: &str| {
            let hits = index.search(&one, &SearchWords::of(text), false, 9).await.expect("search");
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
    async fn the_same_words_are_read_once_and_the_nearest_come_first() {
        let dir = tempfile::tempdir().expect("dir");
        let index = SqliteKnowledgeIndex::new(dir.path());
        let project = ProjectId::new("a").expect("id");
        let new = vec![memory("one", "refund"), memory("two", "deploy"), memory("copy", "refund")];
        index.change(&project, vec![], new).await.expect("change");
        let reader = SubjectReader::OpenAi;
        let unread = index.unread(&project, reader, 9).await.expect("unread");
        assert_eq!(unread.len(), 2);
        let read = |own: &UnreadPiece| match own.text.as_str() {
            "refund" => vec![1.0, 0.0],
            _ => vec![0.0, 1.0],
        };
        let read = unread.iter().map(|own| (own.mark.clone(), read(own))).collect();
        index.keep_subjects(reader, read).await.expect("keep");
        assert_eq!(index.progress(&project, reader).await.expect("progress"), (3, 3));
        assert_eq!(index.progress(&project, SubjectReader::Voyage).await.expect("other").0, 0);

        let near = index.near(&project, reader, vec![0.6, 0.8], 1).await.expect("near");
        assert_eq!((near.nearest[0].0.place.as_str(), near.among.count), ("two", 3));
        assert!((near.nearest[0].1 - 0.8).abs() < 1e-6);
        assert!((near.among.mean - 2.0 / 3.0).abs() < 1e-6);

        // A text that only moves is not read again, and one that is gone leaves nothing.
        let gone = vec![(KnowledgeSource::Memory, "two".to_owned())];
        index.change(&project, gone, vec![memory("moved", "refund")]).await.expect("change");
        assert!(index.unread(&project, reader, 9).await.expect("unread").is_empty());
        let left = index.run(|conn| {
            conn.query_row("SELECT count(*) FROM subjects", [], |row| row.get::<_, u32>(0))
        });
        assert_eq!(left.await.expect("left"), 1);
    }

    #[tokio::test]
    async fn the_words_of_a_cli_count_only_when_they_are_wanted() {
        let dir = tempfile::tempdir().expect("dir");
        let index = SqliteKnowledgeIndex::new(dir.path());
        let project = ProjectId::new("a").expect("id");
        let new = vec![memory("refund", "O estorno vale 90 dias."), memory("tag", "Crie a tag.")];
        index.change(&project, vec![], new).await.expect("change");
        let reader = SubjectReader::Cli;
        let unread = index.unread(&project, reader, 1).await.expect("unread");
        let said = "reembolso, devolução, dinheiro de volta".to_owned();
        index.keep_words(vec![(unread[0].mark.clone(), said)]).await.expect("keep");
        assert_eq!(index.progress(&project, reader).await.expect("progress"), (1, 2));

        let words = SearchWords::of("reembolsar o dinheiro em 90 dias");
        let hits = index.search(&project, &words, true, 9).await.expect("search");
        assert_eq!((hits.len(), hits[0].matched), (1, words.as_slice().len()));
        let hits = index.search(&project, &words, false, 9).await.expect("search");
        assert!(hits[0].matched < words.as_slice().len());

        let gone = vec![(KnowledgeSource::Memory, "refund".to_owned())];
        index.change(&project, gone, vec![]).await.expect("change");
        assert!(index.search(&project, &words, true, 9).await.expect("search").is_empty());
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
