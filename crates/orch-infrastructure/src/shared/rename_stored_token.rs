//! Brings rows stored under a token that changed its name to the current one.

use orch_application::shared::ports::PortError;
use rusqlite::{Connection, params};

/// Replaces `from` with `to` in a column. Names come from the code, never from input.
pub fn rename_stored_token(
    conn: &Connection,
    table: &'static str,
    column: &'static str,
    from: &'static str,
    to: &'static str,
) -> Result<(), PortError> {
    conn.execute(
        &format!("UPDATE {table} SET {column} = ?1 WHERE {column} = ?2"),
        params![to, from],
    )
    .map(|_| ())
    .map_err(|e| PortError::Repository(format!("rename {table}.{column}: {e}")))
}

/// The first stage was stored as `refinement` when it had a name of its own outside the board.
pub fn rename_first_stage(
    conn: &Connection,
    table: &'static str,
    column: &'static str,
) -> Result<(), PortError> {
    rename_stored_token(conn, table, column, "refinement", "specify")
}
