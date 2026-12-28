//! What is kept of an account.

use std::collections::{HashMap, HashSet};

use application::shared::ports::PortError;
use rusqlite::{Connection, OptionalExtension, params};

use super::account_event::AccountEvent;

fn failed(error: &rusqlite::Error) -> PortError {
    PortError::Repository(format!("usage of an account: {error}"))
}

fn place(provider: &str) -> String {
    format!("account:{provider}")
}

/// Until when the account was read, and which one it was.
pub(super) fn last(conn: &Connection, provider: &str) -> Result<Option<(u64, String)>, PortError> {
    conn.query_row(
        "SELECT read_until, json_extract(state, '$.account') FROM usage_history_files
         WHERE path = ?1",
        [place(provider)],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(|e| failed(&e))
}

/// Everything that an account counted from a moment on.
pub(super) struct AccountPart {
    pub(super) account: String,
    pub(super) from_unix_ms: i64,
    pub(super) read_at_unix_ms: u64,
    pub(super) events: Vec<AccountEvent>,
    /// The flattened name of the folder of each conversation.
    pub(super) folders: HashMap<String, String>,
}

/// Puts a part in the place of what was there from its beginning on, or nothing at all. Another
/// account takes the place of everything.
pub(super) fn keep(conn: &Connection, provider: &str, part: &AccountPart) -> Result<(), PortError> {
    let is_same = last(conn, provider)?.is_some_and(|(_, account)| account == part.account);
    let from = if is_same { part.from_unix_ms } else { 0 };
    write(conn, provider, part, from).map_err(|e| failed(&e))
}

fn write(conn: &Connection, provider: &str, part: &AccountPart, from: i64) -> rusqlite::Result<()> {
    let work = conn.unchecked_transaction()?;
    work.execute(
        "DELETE FROM usage_records WHERE source = 'account' AND provider = ?1 AND at_unix_ms >= ?2",
        params![provider, from],
    )?;
    let mut names = HashSet::new();
    let mut same_moment: HashMap<i64, u32> = HashMap::new();
    let mut insert = work.prepare_cached(
        "INSERT INTO usage_records (id, source, provider, model, folder, began_at_unix_ms,
             at_unix_ms, by_program, input, cached, written, written_long, output, cost_usd)
         VALUES (?1, 'account', ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11)",
    )?;
    for event in &part.events {
        // One that came while the pages were read is in two of them.
        if event.name.as_ref().is_some_and(|own| !names.insert(own)) {
            continue;
        }
        let place = same_moment.entry(event.at_unix_ms).or_default();
        *place += 1;
        insert.execute(params![
            format!("account:{provider}:{}:{place}", event.at_unix_ms),
            provider,
            event.model,
            event.conversation.as_ref().and_then(|own| part.folders.get(own)),
            event.at_unix_ms,
            event.by_program,
            event.tokens.input,
            event.tokens.cached,
            event.tokens.written,
            event.tokens.output,
            event.cost_usd,
        ])?;
    }
    drop(insert);
    work.execute(
        "INSERT INTO usage_history_files (path, read_until, state)
         VALUES (?1, ?2, json_object('account', ?3))
         ON CONFLICT (path) DO UPDATE SET read_until = excluded.read_until, state = excluded.state",
        params![place(provider), part.read_at_unix_ms, part.account],
    )?;
    work.commit()
}
