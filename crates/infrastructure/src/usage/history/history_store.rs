//! What is kept of the history of the CLIs.

use application::shared::ports::PortError;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};

use super::counted_answer::CountedAnswer;
use super::log_format::LogState;
use super::log_part::LogPart;

const HOUR_MS: i64 = 60 * 60 * 1_000;

pub(super) fn failed(error: &impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("history of the CLIs: {error}"))
}

/// Until where a file was read, and what its lines said.
pub(super) fn place(conn: &Connection, path: &str) -> Result<(u64, LogState), PortError> {
    let row = conn
        .query_row(
            "SELECT read_until, state FROM usage_history_files WHERE path = ?1",
            [path],
            |row| Ok((row.get::<_, u64>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()
        .map_err(|e| failed(&e))?;
    Ok(row
        .and_then(|(until, state)| Some((until, serde_json::from_str(&state).ok()?)))
        .unwrap_or_default())
}

/// Counts a part and moves the place, both or none.
pub(super) fn keep(
    conn: &Connection,
    provider: &str,
    path: &str,
    part: &LogPart,
) -> Result<(), PortError> {
    let state = serde_json::to_string(&part.state).map_err(|e| failed(&e))?;
    let work = conn.unchecked_transaction().map_err(|e| failed(&e))?;
    for answer in &part.answers {
        count(&work, provider, answer).map_err(|e| failed(&e))?;
    }
    work.execute(
        "INSERT INTO usage_history_files (path, read_until, state) VALUES (?1, ?2, ?3)
         ON CONFLICT (path) DO UPDATE SET read_until = excluded.read_until, state = excluded.state",
        params![path, part.read_until, state],
    )
    .map_err(|e| failed(&e))?;
    work.commit().map_err(|e| failed(&e))
}

fn count(conn: &Connection, provider: &str, answer: &CountedAnswer) -> rusqlite::Result<()> {
    let hash = hash_of(&answer.name);
    let counted: Option<u64> = conn
        .prepare_cached("SELECT output FROM usage_answers WHERE hash = ?1")?
        .query_row([hash], |row| row.get(0))
        .optional()?;
    let mut tokens = answer.tokens;
    if let Some(counted) = counted {
        // The first lines of an answer may be written before its end.
        if tokens.output <= counted {
            return Ok(());
        }
        tokens = domain::TokenCounts { output: tokens.output - counted, ..Default::default() };
    }
    conn.prepare_cached(
        "INSERT INTO usage_answers (hash, output, at_unix_ms) VALUES (?1, ?2, ?3)
         ON CONFLICT (hash) DO UPDATE SET output = excluded.output",
    )?
    .execute(params![hash, answer.tokens.output, answer.at_unix_ms])?;
    let hour = answer.at_unix_ms - answer.at_unix_ms.rem_euclid(HOUR_MS);
    let (model, folder) = (answer.model.as_deref(), answer.folder.as_deref());
    let id = [
        provider,
        &answer.session,
        &hour.to_string(),
        model.unwrap_or_default(),
        folder.unwrap_or_default(),
    ]
    .join("\n");
    // Subagents write to other files, that begin later than their session.
    conn.prepare_cached(
        "INSERT INTO usage_records (id, source, provider, model, folder, began_at_unix_ms,
             at_unix_ms, by_program, input, cached, written, written_long, output)
         VALUES (?1, 'cli', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT (id) DO UPDATE SET
             began_at_unix_ms = min(began_at_unix_ms, excluded.began_at_unix_ms),
             input = input + excluded.input, cached = cached + excluded.cached,
             written = written + excluded.written,
             written_long = written_long + excluded.written_long,
             output = output + excluded.output",
    )?
    .execute(params![
        id,
        provider,
        model,
        folder,
        answer.session_began_at_unix_ms,
        answer.at_unix_ms,
        answer.by_program,
        tokens.input,
        tokens.cached,
        tokens.written,
        tokens.written_long,
        tokens.output,
    ])?;
    Ok(())
}

fn hash_of(name: &str) -> i64 {
    let mut first = [0; 8];
    first.copy_from_slice(&Sha256::digest(name)[..8]);
    i64::from_le_bytes(first)
}

/// Sessions with an answer. Those of subagents belong to one.
pub(super) fn sessions(conn: &Connection) -> Result<u32, PortError> {
    conn.query_row(
        "SELECT count(DISTINCT json_extract(state, '$.session')) FROM usage_history_files",
        [],
        |row| row.get(0),
    )
    .map_err(|e| failed(&e))
}

pub(super) fn erase(conn: &Connection) -> Result<(), PortError> {
    conn.execute_batch(
        "BEGIN IMMEDIATE;
         DELETE FROM usage_records WHERE source IN ('cli', 'account');
         DELETE FROM usage_answers;
         DELETE FROM usage_history_files;
         COMMIT;",
    )
    .map_err(|e| failed(&e))
}
