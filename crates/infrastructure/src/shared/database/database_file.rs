//! [`Database`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use rusqlite::{Connection, TransactionBehavior};

use super::schema::VERSIONS;
use crate::shared::safe_project_path::{create_parent_dirs, guard_persistence_file_path};

const FILE: &str = "code-studio.db";
/// Code of a database written by a newer app, which this one could damage.
const NEWER_VERSION: &str = "storage.newer_version";

/// Opens the one database of this machine, shared by the app and the command line.
#[derive(Debug, Clone)]
pub struct Database {
    path: PathBuf,
}

impl Database {
    /// The database of a configuration folder.
    #[must_use]
    pub fn in_dir(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE) }
    }

    /// Where the database is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// A connection with every table in place. It blocks, so call it from [`Self::run`] or from
    /// a blocking task.
    pub fn open(&self) -> Result<Connection, PortError> {
        guard_persistence_file_path(&self.path, "database")?;
        create_parent_dirs(&self.path)?;
        let mut conn = Connection::open(&self.path).map_err(|e| self.failed(&e))?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA synchronous = NORMAL;")
            .map_err(|e| self.failed(&e))?;
        self.upgrade(&mut conn)?;
        Ok(conn)
    }

    /// Works on a connection outside the async threads.
    pub async fn run<T: Send + 'static>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, PortError> + Send + 'static,
    ) -> Result<T, PortError> {
        let database = self.clone();
        tokio::task::spawn_blocking(move || work(&database.open()?))
            .await
            .map_err(|e| PortError::Repository(format!("database task: {e}")))?
    }

    fn upgrade(&self, conn: &mut Connection) -> Result<(), PortError> {
        if self.version(conn)? == VERSIONS.len() {
            return Ok(());
        }
        // Readers and the one writer do not wait for each other.
        conn.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())).map_err(|e| self.failed(&e))?;
        self.keep_private()?;
        // Another process may be upgrading too: the version only counts inside the transaction.
        let upgrade = conn
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| self.failed(&e))?;
        for tables in VERSIONS.iter().skip(self.version(&upgrade)?) {
            for sql in *tables {
                upgrade.execute_batch(sql).map_err(|e| self.failed(&e))?;
            }
        }
        upgrade
            .pragma_update(None, "user_version", VERSIONS.len())
            .and_then(|()| upgrade.commit())
            .map_err(|e| self.failed(&e))
    }

    fn version(&self, conn: &Connection) -> Result<usize, PortError> {
        let version = conn
            .query_row("PRAGMA user_version", [], |row| row.get::<_, u32>(0))
            .map_err(|e| self.failed(&e))? as usize;
        if version > VERSIONS.len() {
            let subject = self.path.display().to_string();
            return Err(PortError::Refused { code: NEWER_VERSION, subject });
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

    fn failed(&self, error: &rusqlite::Error) -> PortError {
        PortError::Repository(format!("database {}: {error}", self.path.display()))
    }
}

#[cfg(test)]
mod tests {
    use application::shared::ports::PortError;

    use super::{Database, VERSIONS};

    #[test]
    fn many_openers_at_once_get_one_complete_database() {
        let dir = tempfile::tempdir().expect("temp");
        let openers: Vec<_> = (0..8)
            .map(|_| {
                let database = Database::in_dir(dir.path());
                std::thread::spawn(move || database.open().map(drop))
            })
            .collect();
        for opener in openers {
            opener.join().expect("thread").expect("open");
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
