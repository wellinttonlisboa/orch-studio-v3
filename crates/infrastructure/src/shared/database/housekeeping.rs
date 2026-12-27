//! What keeps the database small.

use application::shared::ports::PortError;
use rusqlite::Connection;
use tracing::info;

use super::database_file::Database;

const DAY_MS: i64 = 24 * 60 * 60 * 1_000;
/// History that only grows, with the column of its age, and the days that it stays.
const HISTORY: [(&str, &str, i64); 5] = [
    ("journal_entries", "created_at_unix_ms", 365),
    ("automation_runs", "started_at_unix_ms", 90),
    ("stage_hook_executions", "executed_at_unix_ms", 90),
    ("usage_records", "at_unix_ms", 400),
    ("usage_answers", "at_unix_ms", 400),
];
/// `PRAGMA auto_vacuum` of a database that gives space back in steps.
const INCREMENTAL: u32 = 2;
/// Free pages that stay for what comes next: 8 MB.
const SPARE_PAGES: u32 = 2_000;

impl Database {
    /// Forgets old history and gives free space back to the disk. Meant for a quiet moment: the
    /// first time it writes the whole file again.
    pub async fn tidy(&self, now_unix_ms: u64) -> Result<(), PortError> {
        let now = i64::try_from(now_unix_ms).unwrap_or(i64::MAX);
        let database = self.clone();
        self.run(move |conn| tidy(conn, now).map_err(|e| database.failed(&e))).await
    }
}

fn tidy(conn: &Connection, now: i64) -> rusqlite::Result<()> {
    for (table, age, days) in HISTORY {
        let sql = format!("DELETE FROM {table} WHERE {age} < ?1");
        let gone = conn.execute(&sql, [now - days * DAY_MS])?;
        if gone > 0 {
            info!(table, gone, "old history forgotten");
        }
    }
    let number = |sql: &str| conn.query_row(sql, [], |row| row.get::<_, u32>(0));
    if number("PRAGMA auto_vacuum")? == INCREMENTAL {
        let free = number("PRAGMA freelist_count")?;
        if free > SPARE_PAGES {
            // Each step gives one page back.
            let mut steps =
                conn.prepare(&format!("PRAGMA incremental_vacuum({})", free - SPARE_PAGES))?;
            let mut pages = steps.query([])?;
            while pages.next()?.is_some() {}
        }
    } else {
        conn.execute_batch("PRAGMA auto_vacuum = INCREMENTAL; VACUUM;")?;
    }
    conn.execute_batch("PRAGMA optimize;")?;
    // Until here what was given back only is in the log of the writes.
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
}

#[cfg(test)]
mod tests {
    use super::{DAY_MS, Database, INCREMENTAL};

    #[tokio::test]
    async fn old_history_goes_and_its_space_comes_back() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let fill = |day: i64, count: u32| {
            let conn = database.open().expect("open");
            let sql = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < ?2)
                INSERT INTO journal_entries (id, source, actor_kind, actor_name, command_or_title,
                    working_directory, status, output_summary, created_at_unix_ms)
                SELECT ?1 || '-' || i, 's', 'k', 'n', 'c', '', 'ok', hex(zeroblob(2000)), ?1 FROM n";
            conn.execute(sql, rusqlite::params![day * DAY_MS, count]).expect("fill");
        };
        fill(0, 6_000);
        fill(300, 2);
        let size = || std::fs::metadata(database.path()).expect("meta").len();
        let now = u64::try_from(400 * DAY_MS).expect("now");
        for incremental in [true, false] {
            if !incremental {
                // As the databases of earlier versions are.
                let conn = database.open().expect("open");
                conn.execute_batch("PRAGMA auto_vacuum = NONE; VACUUM;").expect("none");
                drop(conn);
                fill(0, 6_000);
            }
            database.open().expect("open").execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").ok();
            let before = size();
            database.tidy(now).await.expect("tidy");
            assert!(size() < before / 2, "{before} -> {}", size());
            let conn = database.open().expect("open");
            let number =
                |sql: &str| conn.query_row(sql, [], |row| row.get::<_, u32>(0)).expect("number");
            assert_eq!(number("SELECT count(*) FROM journal_entries"), 2);
            assert_eq!(number("PRAGMA auto_vacuum"), INCREMENTAL);
        }
    }
}
