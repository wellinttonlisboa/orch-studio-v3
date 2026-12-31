//! [`Database`].

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use application::shared::ports::PortError;
use rusqlite::{Connection, ErrorCode, TransactionBehavior};

use super::backup::keep_backup;
use super::idle_connections::{IdleConnections, Lease};
use super::schema::VERSIONS;
use crate::shared::safe_project_path::{create_parent_dirs, guard_persistence_file_path};

const FILE: &str = "code-studio.db";
/// Who writes waits this long for another writer. The housekeeping may take many seconds.
const PATIENCE: Duration = Duration::from_secs(30);
/// Pause between tries when SQLite returns busy during a journal-mode change.
const BUSY_PAUSE: Duration = Duration::from_millis(5);
/// Code of a database written by a newer app, which this one could damage.
const NEWER_VERSION: &str = "storage.newer_version";

/// Failure of one open attempt. Busy is retried; every other failure is final.
enum OpenFail {
    Busy(rusqlite::Error),
    Failed(PortError),
}

/// Opens the one database of this machine, shared by the app and the command line. Clones share
/// their connections.
#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
    idle: Arc<IdleConnections>,
}

impl Database {
    /// The database of a configuration folder.
    #[must_use]
    pub fn in_dir(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE), idle: Arc::default() }
    }

    /// Where the database is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A connection with every table in place, which stays open for whoever comes next. It blocks,
    /// so call it from [`Self::run`] or from a blocking task.
    pub fn open(&self) -> Result<Lease, PortError> {
        let deadline = Instant::now() + PATIENCE;
        loop {
            match self.open_now() {
                Ok(lease) => return Ok(lease),
                Err(OpenFail::Busy(_)) if Instant::now() < deadline => {
                    std::thread::sleep(BUSY_PAUSE);
                }
                Err(OpenFail::Busy(error)) => return Err(self.failed(&error)),
                Err(OpenFail::Failed(error)) => return Err(error),
            }
        }
    }

    fn open_now(&self) -> Result<Lease, OpenFail> {
        // Whoever deletes the file wants a new one.
        if !self.path.exists() {
            self.idle.clear();
        }
        let mut conn = match self.idle.take() {
            Some(conn) => conn,
            None => self.connect()?,
        };
        // Another process may have upgraded it in the meantime.
        self.upgrade(&mut conn)?;
        Ok(Lease::new(conn, Arc::clone(&self.idle)))
    }

    fn connect(&self) -> Result<Connection, OpenFail> {
        guard_persistence_file_path(&self.path, "database").map_err(OpenFail::Failed)?;
        create_parent_dirs(&self.path).map_err(OpenFail::Failed)?;
        let conn = Connection::open(&self.path).map_err(|e| self.open_fail(e))?;
        conn.busy_timeout(PATIENCE).map_err(|e| self.open_fail(e))?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")
            .map_err(|e| self.open_fail(e))?;
        Ok(conn)
    }

    /// Works on a connection outside the async threads.
    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, PortError> + Send + 'static,
    ) -> Result<T, PortError> {
        let database = self.clone();
        tokio::task::spawn_blocking(move || work(&*database.open()?))
            .await
            .map_err(|e| PortError::Repository(format!("database task: {e}")))?
    }

    fn upgrade(&self, conn: &mut Connection) -> Result<(), OpenFail> {
        let version = self.version(conn)?;
        if version == VERSIONS.len() {
            return Ok(());
        }
        if version == 0 {
            // Only a file without tables takes it. The housekeeping does it for the others.
            conn.execute_batch("PRAGMA auto_vacuum = INCREMENTAL")
                .map_err(|e| self.open_fail(e))?;
        } else {
            keep_backup(conn, &self.path, version).map_err(OpenFail::Failed)?;
        }
        // Readers and the one writer do not wait for each other.
        enter_wal(conn).map_err(|e| self.open_fail(e))?;
        self.keep_private().map_err(OpenFail::Failed)?;
        // Another process may be upgrading too: the version only counts inside the transaction.
        let upgrade = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| self.open_fail(e))?;
        for tables in VERSIONS.iter().skip(self.version(&upgrade)?) {
            for sql in *tables {
                upgrade.execute_batch(sql).map_err(|e| self.open_fail(e))?;
            }
        }
        upgrade
            .pragma_update(None, "user_version", VERSIONS.len())
            .and_then(|()| upgrade.commit())
            .map_err(|e| self.open_fail(e))
    }

    fn version(&self, conn: &Connection) -> Result<usize, OpenFail> {
        let version = conn
            .query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0))
            .map_err(|e| self.open_fail(e))? as usize;
        if version > VERSIONS.len() {
            let subject = self.path.display().to_string();
            return Err(OpenFail::Failed(PortError::Refused { code: NEWER_VERSION, subject }));
        }
        Ok(version)
    }

    /// It holds conversations and the fingerprints of paired devices.
    #[cfg(unix)]
    fn keep_private(&self) -> Result<(), PortError> {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&self.path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| PortError::Io(format!("protect {}: {e}", self.path.display())))
    }

    #[cfg(not(unix))]
    #[allow(clippy::unused_self, clippy::unnecessary_wraps)]
    fn keep_private(&self) -> Result<(), PortError> {
        Ok(())
    }

    pub(super) fn failed(&self, error: &rusqlite::Error) -> PortError {
        PortError::Repository(format!("database {}: {error}", self.path.display()))
    }

    fn open_fail(&self, error: rusqlite::Error) -> OpenFail {
        if busy(&error) { OpenFail::Busy(error) } else { OpenFail::Failed(self.failed(&error)) }
    }
}

/// SQLite returns busy at once when another connection is changing the journal mode, even with a
/// busy timeout. The caller retries until [`PATIENCE`].
fn busy(error: &rusqlite::Error) -> bool {
    matches!(error.sqlite_error_code(), Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked))
}

/// Turns on WAL. A file that is already in WAL stays there, so later openers skip the exclusive
/// conversion that races on a new database.
fn enter_wal(conn: &Connection) -> rusqlite::Result<()> {
    let mode: String = conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?;
    if mode.eq_ignore_ascii_case("wal") {
        return Ok(());
    }
    conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))
}

#[cfg(test)]
mod tests {
    use application::shared::ports::PortError;

    use super::{Database, VERSIONS};

    #[test]
    fn many_openers_at_once_get_one_complete_database() {
        // A new file races on the WAL conversion; one round of eight threads can miss it.
        for _ in 0..40 {
            let dir = tempfile::tempdir().expect("temp");
            let openers: Vec<_> = (0..12)
                .map(|_| {
                    let database = Database::in_dir(dir.path());
                    std::thread::spawn(move || database.open().map(drop))
                })
                .collect();
            for opener in openers {
                opener.join().expect("thread").expect("open");
            }
        }
    }

    #[test]
    fn runs_kept_before_conversations_had_them_belong_to_their_cards() {
        let dir = tempfile::tempdir().expect("temp");
        let file = dir.path().join("code-studio.db");
        let before = rusqlite::Connection::open(&file).expect("open");
        for sql in VERSIONS.iter().take(2).flat_map(|tables| *tables) {
            before.execute_batch(sql).expect("tables");
        }
        before.pragma_update(None, "user_version", 2).expect("version");
        before
            .execute_batch("INSERT INTO agent_runs VALUES ('run', 'p', 'c1', 1, '{}', '{}')")
            .expect("run");
        drop(before);
        let now = Database::in_dir(dir.path()).open().expect("upgrade");
        let owner: String =
            now.query_row("SELECT owner FROM agent_runs", [], |row| row.get(0)).expect("run");
        assert_eq!(owner, "card:c1");
    }

    #[test]
    fn the_app_describes_its_profiles_again_but_not_the_ones_a_person_described() {
        let dir = tempfile::tempdir().expect("temp");
        let before = rusqlite::Connection::open(dir.path().join("code-studio.db")).expect("open");
        for sql in VERSIONS.iter().take(5).flat_map(|tables| *tables) {
            before.execute_batch(sql).expect("tables");
        }
        before.pragma_update(None, "user_version", 5).expect("version");
        for profile in [["qa", "Test design and review"], ["architect", "My words"]] {
            let row = "INSERT INTO agent_profiles VALUES
                (?1, ?1, 'n', ?2, 'p', 'm', 'high', 'read_only', '[]', '[]', '[]', NULL, 1)";
            before.execute(row, profile).expect("profile");
        }
        drop(before);
        let now = Database::in_dir(dir.path()).open().expect("upgrade");
        let role = |id: &str| -> String {
            let sql = "SELECT role FROM agent_profiles WHERE id = ?1";
            now.query_row(sql, [id], |row| row.get(0)).expect("role")
        };
        assert_eq!(["qa", "architect"].map(role), ["", "My words"]);
    }

    #[test]
    fn a_run_kept_whole_is_divided_and_a_copy_stays() {
        let dir = tempfile::tempdir().expect("temp");
        let before = rusqlite::Connection::open(dir.path().join("code-studio.db")).expect("open");
        for sql in VERSIONS.iter().take(6).flat_map(|tables| *tables) {
            before.execute_batch(sql).expect("tables");
        }
        before.pragma_update(None, "user_version", 6).expect("version");
        let body = r#"{"items":[{"id":"a"},{"id":"b"}],"limited":false,"raw":"words"}"#;
        for (id, body) in [("run", body), ("broken", "not json")] {
            let row = "INSERT INTO agent_runs VALUES (?1, 'p', 'card:c', 1, '{}', ?2, NULL)";
            before.execute(row, rusqlite::params![id, body]).expect("run");
        }
        drop(before);
        let now = Database::in_dir(dir.path()).open().expect("upgrade");
        let text = |sql: &str| -> String { now.query_row(sql, [], |row| row.get(0)).expect(sql) };
        let items = "SELECT group_concat(run_id || place || body) FROM agent_run_items";
        assert_eq!(text(items), r#"run0{"id":"a"},run1{"id":"b"}"#);
        assert_eq!(text("SELECT text FROM agent_run_raw"), "words");
        assert_eq!(text("SELECT body FROM agent_runs WHERE id = 'run'"), r#"{"limited":false}"#);
        assert_eq!(text("SELECT body FROM agent_runs WHERE id = 'broken'"), "not json");

        let copy = dir.path().join("backups/code-studio-v6.db");
        let copy = rusqlite::Connection::open(copy).expect("copy");
        let runs: u32 =
            copy.query_row("SELECT count(*) FROM agent_runs", [], |row| row.get(0)).expect("runs");
        assert_eq!(runs, 2);
    }

    #[test]
    fn what_was_recorded_in_nine_stages_is_told_in_six() {
        let dir = tempfile::tempdir().expect("temp");
        let before = rusqlite::Connection::open(dir.path().join("code-studio.db")).expect("open");
        for sql in VERSIONS.iter().take(15).flat_map(|tables| *tables) {
            before.execute_batch(sql).expect("tables");
        }
        before.pragma_update(None, "user_version", 15).expect("version");
        let summary = r#"{"stage":"verdict","provider":"codex","status":"completed"}"#;
        for (id, summary) in [("run", summary), ("broken", "not json")] {
            let row = "INSERT INTO agent_runs (id, project_id, owner, started_at_unix_ms, summary,
                body, keeper) VALUES (?1, 'p', 'card:c', 1, ?2, '{}', 'x')";
            before.execute(row, rusqlite::params![id, summary]).expect("run");
        }
        before.execute_batch(
            "INSERT INTO usage_records (id, source, provider, stage, began_at_unix_ms, at_unix_ms)
                VALUES ('run', 'app', 'codex', 'verdict', 1, 1)",
        )
        .expect("usage");
        let profile = "INSERT INTO agent_profiles VALUES ('qa', 'qa', 'n', '', 'p', 'm', 'high',
            'read_only', '[\"test_design\",\"review\"]', '[]', '[]', NULL, 1)";
        before.execute(profile, []).expect("profile");
        let trigger =
            "INSERT INTO event_triggers VALUES ('t', NULL, 'n', 'e', 'prompts', 'a', NULL,
            1, 1, 1)";
        before.execute(trigger, []).expect("trigger");
        drop(before);
        let now = Database::in_dir(dir.path()).open().expect("upgrade");
        let text = |sql: &str| -> String { now.query_row(sql, [], |row| row.get(0)).expect(sql) };
        let run = "SELECT json_extract(summary, '$.stage') FROM agent_runs WHERE id = 'run'";
        assert_eq!(text(run), "review");
        assert_eq!(text("SELECT stage FROM usage_records WHERE id = 'run'"), "review");
        assert_eq!(text("SELECT stage_filter FROM event_triggers"), "tasks");
        let bindings = "SELECT stage_bindings_json FROM agent_profiles";
        assert_eq!(text(bindings), r#"["plan","review"]"#);
    }

    #[test]
    fn a_new_database_needs_no_copy_and_connections_are_used_again() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        let mark = "CREATE TEMP TABLE mark (x)";
        database.open().expect("open").execute_batch(mark).expect("mark");
        // A temporary table lives in its connection.
        let clones = [database.clone(), database.clone()];
        for own in &clones {
            assert!(own.open().expect("open").execute_batch(mark).is_err());
        }
        assert!(!dir.path().join("backups").exists());

        std::fs::remove_file(database.path()).expect("remove");
        database.open().expect("open").execute_batch(mark).expect("a new file");
    }

    #[test]
    fn a_database_of_a_newer_app_is_left_alone() {
        let dir = tempfile::tempdir().expect("temp");
        let database = Database::in_dir(dir.path());
        database.open().expect("open").pragma_update(None, "user_version", 99).expect("version");
        let error = database.open().expect_err("refused");
        assert!(matches!(error, PortError::Refused { code: "storage.newer_version", .. }));
    }

    #[cfg(unix)]
    #[test]
    fn only_the_user_reads_it_and_links_are_refused() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        let dir = tempfile::tempdir().expect("temp");
        Database::in_dir(dir.path()).open().expect("open");
        let file = dir.path().join("code-studio.db");
        assert_eq!(std::fs::metadata(&file).expect("meta").permissions().mode() & 0o777, 0o600);
        let linked = dir.path().join("linked");
        std::fs::create_dir(&linked).expect("dir");
        symlink(&file, linked.join("code-studio.db")).expect("link");
        assert!(Database::in_dir(&linked).open().is_err());
    }
}
