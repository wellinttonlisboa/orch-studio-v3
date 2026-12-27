//! The parts of a run that the history keeps beside it, so that a run that happens does not write
//! all of itself again every few seconds.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};

use domain::{AgentRunId, AgentRunRecord, AgentRunStatus};
use rusqlite::{Connection, params};
use tracing::warn;

use super::stored_agent_run::{StoredItemRow, StoredPieces};

/// What the database already has of each run that happens.
#[derive(Default)]
pub(super) struct WrittenRuns(Mutex<HashMap<String, Written>>);

#[derive(Default)]
struct Written {
    /// A mark of each item as it was written.
    items: Vec<u64>,
    /// Bytes of the raw output until the end of the last piece.
    raw_end: u64,
}

/// What a save has to write.
pub(super) struct NewPieces {
    /// Whether what is there goes away first.
    whole: bool,
    /// Place and text.
    items: Vec<(usize, String)>,
    /// Bytes before the raw output that is still kept.
    raw_start: u64,
    /// Where the new raw output begins, and what it is.
    raw: Option<(u64, String)>,
}

impl WrittenRuns {
    /// What changed since the last save, or everything when it is the first or the last one.
    pub(super) fn news(&self, record: &AgentRunRecord) -> serde_json::Result<NewPieces> {
        if record.snapshot.status() != AgentRunStatus::Running {
            return NewPieces::whole(record);
        }
        let raw_end = record.raw_start + length(&record.raw);
        let mut runs = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let id = record.snapshot.id().as_str();
        let Some(written) = runs.get_mut(id) else {
            let pieces = NewPieces::whole(record)?;
            let items = pieces.items.iter().map(|(_, text)| mark(text)).collect();
            runs.insert(id.to_owned(), Written { items, raw_end });
            drop(runs);
            return Ok(pieces);
        };
        let mut items = Vec::new();
        for (place, item) in record.log.items.iter().enumerate() {
            let text = serde_json::to_string(&StoredItemRow::new(item.clone()))?;
            let mark = mark(&text);
            match written.items.get_mut(place) {
                Some(known) if *known == mark => continue,
                Some(known) => *known = mark,
                None => written.items.push(mark),
            }
            items.push((place, text));
        }
        let start = written.raw_end.max(record.raw_start);
        written.raw_end = raw_end;
        drop(runs);
        let new = usize::try_from(start - record.raw_start).ok();
        let new = new.and_then(|at| record.raw.get(at..)).filter(|new| !new.is_empty());
        let raw = new.map(|new| (start, new.to_owned()));
        Ok(NewPieces { whole: false, items, raw_start: record.raw_start, raw })
    }

    pub(super) fn forget(&self, id: &AgentRunId) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(id.as_str());
    }
}

impl NewPieces {
    /// Every piece of a run.
    pub(super) fn whole(record: &AgentRunRecord) -> serde_json::Result<Self> {
        let texts = record.log.items.iter().cloned().map(StoredItemRow::new);
        let texts = texts.map(|item| serde_json::to_string(&item));
        let raw = (!record.raw.is_empty()).then(|| (record.raw_start, record.raw.clone()));
        Ok(Self {
            whole: true,
            items: texts.collect::<serde_json::Result<Vec<_>>>()?.into_iter().enumerate().collect(),
            raw_start: record.raw_start,
            raw,
        })
    }

    pub(super) fn write(&self, conn: &Connection, run_id: &str) -> rusqlite::Result<()> {
        if self.whole {
            conn.execute("DELETE FROM agent_run_items WHERE run_id = ?1", [run_id])?;
            conn.execute("DELETE FROM agent_run_raw WHERE run_id = ?1", [run_id])?;
        }
        let mut put = conn.prepare_cached(
            "INSERT INTO agent_run_items (run_id, place, body) VALUES (?1, ?2, ?3)
             ON CONFLICT (run_id, place) DO UPDATE SET body = excluded.body",
        )?;
        for (place, text) in &self.items {
            put.execute(params![run_id, i64::try_from(*place).unwrap_or(i64::MAX), text])?;
        }
        if let Some((start, text)) = &self.raw {
            conn.execute(
                "INSERT INTO agent_run_raw (run_id, start, text) VALUES (?1, ?2, ?3)",
                params![run_id, signed(*start), text],
            )?;
        }
        // Pieces of which nothing is kept anymore.
        conn.execute(
            "DELETE FROM agent_run_raw
             WHERE run_id = ?1 AND start + length(CAST(text AS BLOB)) <= ?2",
            params![run_id, signed(self.raw_start)],
        )?;
        Ok(())
    }
}

/// An item that cannot be read is skipped: the others still tell the run.
pub(super) fn read_pieces(conn: &Connection, run_id: &str) -> rusqlite::Result<StoredPieces> {
    let texts = |sql: &str| -> rusqlite::Result<Vec<String>> {
        conn.prepare(sql)?.query_map([run_id], |row| row.get(0))?.collect()
    };
    let items = texts("SELECT body FROM agent_run_items WHERE run_id = ?1 ORDER BY place")?;
    let items = items.iter().filter_map(|text| {
        let read = serde_json::from_str(text);
        read.inspect_err(|error| warn!(%error, run_id, "skip unreadable item of a run")).ok()
    });
    let raw = texts("SELECT text FROM agent_run_raw WHERE run_id = ?1 ORDER BY start")?;
    Ok(StoredPieces { items: items.collect(), raw: raw.concat() })
}

fn mark(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}

fn length(text: &str) -> u64 {
    u64::try_from(text.len()).unwrap_or(u64::MAX)
}

fn signed(bytes: u64) -> i64 {
    i64::try_from(bytes).unwrap_or(i64::MAX)
}
