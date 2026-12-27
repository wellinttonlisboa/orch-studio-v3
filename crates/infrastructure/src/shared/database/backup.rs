//! The copy of the database that stays when the app upgrades it.

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use rusqlite::Connection;
use tracing::{info, warn};

const FOLDER: &str = "backups";
/// Copies that stay. An older one is of little use, and a database may have a gigabyte.
const KEPT: usize = 2;
/// Code of an upgrade that did not begin because its copy could not be made.
const NO_BACKUP: &str = "storage.backup_failed";

/// Copies the database as it is. To go back, the copy takes the place of `code-studio.db` while the
/// app is closed.
pub(super) fn keep_backup(conn: &Connection, path: &Path, version: usize) -> Result<(), PortError> {
    let folder = path.with_file_name(FOLDER);
    copy(conn, &folder, version).map_err(|error| {
        warn!(%error, folder = %folder.display(), "the database was not copied before its upgrade");
        PortError::Refused { code: NO_BACKUP, subject: folder.display().to_string() }
    })?;
    info!(version, folder = %folder.display(), "database copied before its upgrade");
    if let Err(error) = forget_old(&folder) {
        warn!(%error, "old copies of the database remain");
    }
    Ok(())
}

fn copy(
    conn: &Connection,
    folder: &Path,
    version: usize,
) -> Result<(), Box<dyn std::error::Error>> {
    std::fs::create_dir_all(folder)?;
    only_for_the_user(folder, 0o700)?;
    // It only gets its name when it is complete, and another process may be doing the same.
    let unfinished = folder.join(format!("{}.tmp", std::process::id()));
    let _ = std::fs::remove_file(&unfinished);
    let copied = conn
        .execute("VACUUM INTO ?1", [unfinished.to_string_lossy()])
        .map_err(Box::<dyn std::error::Error>::from)
        .and_then(|_| Ok(only_for_the_user(&unfinished, 0o600)?))
        .and_then(|()| Ok(std::fs::rename(&unfinished, folder.join(name(version)))?));
    if copied.is_err() {
        let _ = std::fs::remove_file(&unfinished);
    }
    copied
}

fn name(version: usize) -> String {
    format!("code-studio-v{version}.db")
}

fn forget_old(folder: &Path) -> std::io::Result<()> {
    let mut copies: Vec<(usize, PathBuf)> = std::fs::read_dir(folder)?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let own = path.file_name()?.to_str()?;
            let version = own.strip_prefix("code-studio-v")?.strip_suffix(".db")?;
            Some((version.parse().ok()?, path))
        })
        .collect();
    copies.sort_unstable();
    let old = copies.len().saturating_sub(KEPT);
    copies.into_iter().take(old).try_for_each(|(_, path)| std::fs::remove_file(path))
}

#[cfg(unix)]
fn only_for_the_user(path: &Path, mode: u32) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
#[allow(clippy::unnecessary_wraps)]
fn only_for_the_user(_path: &Path, _mode: u32) -> std::io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Connection, keep_backup};

    #[test]
    fn the_last_copies_stay_and_only_the_user_reads_them() {
        let dir = tempfile::tempdir().expect("temp");
        let conn = Connection::open_in_memory().expect("open");
        conn.execute_batch("CREATE TABLE t (x)").expect("table");
        let path = dir.path().join("code-studio.db");
        for version in [9, 10, 11, 11] {
            keep_backup(&conn, &path, version).expect("copy");
        }
        let mut names: Vec<_> = std::fs::read_dir(dir.path().join("backups"))
            .expect("folder")
            .map(|entry| entry.expect("entry").file_name().into_string().expect("name"))
            .collect();
        names.sort();
        assert_eq!(names, ["code-studio-v10.db", "code-studio-v11.db"]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let copy = dir.path().join("backups/code-studio-v11.db");
            assert_eq!(copy.metadata().expect("meta").permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn without_a_copy_there_is_no_upgrade() {
        let dir = tempfile::tempdir().expect("temp");
        std::fs::write(dir.path().join("backups"), "a file in the way").expect("file");
        let conn = Connection::open_in_memory().expect("open");
        let error = keep_backup(&conn, &dir.path().join("code-studio.db"), 1).expect_err("refused");
        assert_eq!(error.message().0, "storage.backup_failed");
    }
}
