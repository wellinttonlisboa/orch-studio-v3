use std::path::Path;

use application::shared::ports::PortError;
use rusqlite::{Connection, OpenFlags};
use tracing::info;

use super::failed;
use crate::shared::database::Database;

const PREVIOUS_DIR: &str = "orch-studio";
const PREVIOUS_DATABASE: &str = "orch.db";
/// Files that only matter while the app runs.
const TEMPORARY: [&str; 4] = ["locks", "runs", "orch.db-wal", "orch.db-shm"];

/// Starts `config_dir` as a copy of the previous one, which stays as it was. It does nothing when
/// the new folder is already there.
pub async fn adopt_config_dir(config_dir: &Path) -> Result<(), PortError> {
    let config_dir = config_dir.to_owned();
    tokio::task::spawn_blocking(move || adopt(&config_dir))
        .await
        .map_err(|e| PortError::Io(format!("configuration task: {e}")))?
}

fn adopt(config_dir: &Path) -> Result<(), PortError> {
    let previous = config_dir.with_file_name(PREVIOUS_DIR);
    if config_dir.exists() || !previous.is_dir() {
        return Ok(());
    }
    // It only gets its name when it is complete: a cut copy is never taken for the real one.
    let copy = config_dir.with_file_name(format!("code-studio.{}.tmp", std::process::id()));
    if copy.exists() {
        std::fs::remove_dir_all(&copy).map_err(|e| failed("clear", &copy, &e))?;
    }
    copy_folder(&previous, &copy)?;
    let database = previous.join(PREVIOUS_DATABASE);
    if database.is_file() {
        copy_database(&database, Database::in_dir(&copy).path())?;
    }
    if let Err(error) = std::fs::rename(&copy, config_dir) {
        let _ = std::fs::remove_dir_all(&copy);
        // Another process may have finished first.
        if !config_dir.is_dir() {
            return Err(failed("name", config_dir, &error));
        }
    }
    info!(from = %previous.display(), "configuration copied from the previous name");
    Ok(())
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), PortError> {
    std::fs::create_dir_all(to).map_err(|e| failed("create", to, &e))?;
    let permissions = from.metadata().map_err(|e| failed("read", from, &e))?.permissions();
    std::fs::set_permissions(to, permissions).map_err(|e| failed("protect", to, &e))?;
    for entry in std::fs::read_dir(from).map_err(|e| failed("read", from, &e))? {
        let entry = entry.map_err(|e| failed("read", from, &e))?;
        let (name, path) = (entry.file_name(), entry.path());
        if name == PREVIOUS_DATABASE || TEMPORARY.iter().any(|own| name == *own) {
            continue;
        }
        let kind = entry.file_type().map_err(|e| failed("read", &path, &e))?;
        if kind.is_dir() {
            copy_folder(&path, &to.join(name))?;
        } else if path.is_file() {
            std::fs::copy(&path, to.join(name)).map_err(|e| failed("copy", &path, &e))?;
        }
    }
    Ok(())
}

/// Copies through `SQLite`, which includes what is still outside the main file.
fn copy_database(from: &Path, to: &Path) -> Result<(), PortError> {
    let broken =
        |error: rusqlite::Error| PortError::Repository(format!("copy {}: {error}", from.display()));
    Connection::open_with_flags(from, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .and_then(|old| old.execute("VACUUM INTO ?1", [to.to_string_lossy()]))
        .map_err(broken)?;
    Connection::open(to)
        .and_then(|new| new.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(())))
        .map_err(broken)?;
    let permissions = from.metadata().map_err(|e| failed("read", from, &e))?.permissions();
    std::fs::set_permissions(to, permissions).map_err(|e| failed("protect", to, &e))
}
