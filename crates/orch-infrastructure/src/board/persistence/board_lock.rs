//! [`BoardLock`].

use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::{Duration, Instant};

use orch_application::shared::ports::PortError;
use orch_domain::ProjectId;
use sha2::{Digest, Sha256};

const BUSY: &str = "board.busy";
const RETRY_EVERY: Duration = Duration::from_millis(15);

/// Operating system lock on one board, shared by every process of the user. The system releases
/// it when the holder drops it or dies.
pub struct BoardLock {
    _file: File,
}

impl BoardLock {
    /// Waits up to `wait` for the lock of `board_path`.
    pub async fn acquire(
        locks_dir: &Path,
        board_path: &Path,
        project_id: &ProjectId,
        wait: Duration,
    ) -> Result<Self, PortError> {
        let io = |e: std::io::Error| PortError::Io(format!("lock {}: {e}", board_path.display()));
        std::fs::create_dir_all(locks_dir).map_err(io)?;
        // The same project may be registered through different spellings of its path.
        let root = board_path.ancestors().nth(2).unwrap_or(board_path);
        let root = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let name = format!("board-{:x}.lock", Sha256::digest(root.as_os_str().as_encoded_bytes()));
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(locks_dir.join(name))
            .map_err(io)?;
        let deadline = Instant::now() + wait;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Self { _file: file }),
                Err(TryLockError::Error(error)) => return Err(io(error)),
                Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                    tokio::time::sleep(RETRY_EVERY).await;
                }
                Err(TryLockError::WouldBlock) => {
                    return Err(PortError::Refused {
                        code: BUSY,
                        subject: project_id.as_str().to_owned(),
                    });
                }
            }
        }
    }
}
