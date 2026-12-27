//! [`RunKeeper`].

use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use application::shared::ports::PortError;
use application::shared::unique_entity_id::unique_entity_id;

/// Says which runs of the database still happen. An app that runs agents holds an operating system
/// lock, and signs its runs with the name of it. The system releases the lock when the app ends in
/// any way, so a run signed by a free lock is happening nowhere.
pub(super) struct RunKeeper {
    dir: PathBuf,
    name: String,
    lock: Mutex<Option<File>>,
}

impl RunKeeper {
    pub(super) fn new(dir: PathBuf) -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis();
        let name = unique_entity_id("runs", i64::try_from(now).unwrap_or_default());
        Self { dir, name, lock: Mutex::new(None) }
    }

    /// The signature of this app. From here on others see that it is here.
    pub(super) fn sign(&self) -> Result<String, PortError> {
        let mut lock = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        if lock.is_none() {
            let failed = |e: &dyn std::fmt::Display| PortError::Io(format!("lock of runs: {e}"));
            std::fs::create_dir_all(&self.dir).map_err(|e| failed(&e))?;
            let file = File::create(path(&self.dir, &self.name)).map_err(|e| failed(&e))?;
            file.try_lock().map_err(|e| failed(&e))?;
            *lock = Some(file);
        }
        drop(lock);
        Ok(self.name.clone())
    }

    /// Whether the app that signed as `name` ended. In doubt it did not.
    pub(super) fn is_gone(&self, name: &str) -> bool {
        if name == self.name {
            return false;
        }
        match File::open(path(&self.dir, name)) {
            Ok(file) => !matches!(file.try_lock(), Err(TryLockError::WouldBlock)),
            Err(error) => error.kind() == std::io::ErrorKind::NotFound,
        }
    }

    /// Removes what is left of an app that ended.
    pub(super) fn clear(&self, name: &str) {
        let _ = std::fs::remove_file(path(&self.dir, name));
    }
}

impl Drop for RunKeeper {
    fn drop(&mut self) {
        let lock = self.lock.get_mut().unwrap_or_else(PoisonError::into_inner);
        let signed = lock.take().is_some();
        if signed {
            self.clear(&self.name);
        }
    }
}

fn path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.lock"))
}
