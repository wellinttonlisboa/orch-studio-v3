//! [`LocalCliHistory`].

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use application::shared::ports::{Clock, PortError};
use application::usage::ports::{CliHistory, CliHistoryStatus};
use async_trait::async_trait;
use tokio::sync::{Mutex, OwnedMutexGuard};
use tracing::warn;

use super::claude_code_log::ClaudeCodeLog;
use super::codex_log::CodexLog;
use super::history_folders::{HistoryFolders, logs_in};
use super::history_store::{erase, failed, keep, place, sessions};
use super::log_format::LogFormat;
use super::log_part::LogPart;
use crate::shared::database::Database;
use crate::usage::account::AccountHistory;

/// Reads the sessions that the CLIs write on this computer, each line once. Only the tokens go to
/// the database.
#[derive(Clone)]
pub struct LocalCliHistory {
    database: Database,
    folders: HistoryFolders,
    account: Option<AccountHistory>,
    clock: Arc<dyn Clock>,
    /// Held while something reads or erases.
    busy: Arc<Mutex<()>>,
    stop: Arc<AtomicBool>,
    /// Zero until the first reading ends.
    read_at: Arc<AtomicU64>,
}

impl LocalCliHistory {
    /// Reads from the folders, and from an account if there is one, to the database.
    #[must_use]
    pub fn new(
        database: Database,
        folders: HistoryFolders,
        account: Option<AccountHistory>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            database,
            folders,
            account,
            clock,
            busy: Arc::default(),
            stop: Arc::default(),
            read_at: Arc::default(),
        }
    }

    async fn read(self, _busy: OwnedMutexGuard<()>, fresh: bool) {
        let formats: [(Arc<dyn LogFormat>, &[PathBuf]); 2] = [
            (Arc::new(ClaudeCodeLog), &self.folders.claude_code),
            (Arc::new(CodexLog), &self.folders.codex),
        ];
        for (format, folders) in formats {
            let folders = folders.to_vec();
            let list = move || folders.iter().flat_map(|own| logs_in(own)).collect::<Vec<_>>();
            for path in tokio::task::spawn_blocking(list).await.unwrap_or_default() {
                // One that cannot be read does not hide the others.
                if let Err(error) = self.read_file(&format, &path).await {
                    warn!(%error, path = %path.display(), "a session of a CLI was not read");
                }
                if self.stop.load(Ordering::Acquire) {
                    return;
                }
            }
        }
        if let Some(account) = &self.account {
            account.read(fresh).await;
        }
        self.read_at.store(self.clock.unix_millis(), Ordering::Release);
    }

    async fn read_file(
        &self,
        format: &Arc<dyn LogFormat>,
        path: &std::path::Path,
    ) -> Result<(), PortError> {
        while !self.stop.load(Ordering::Acquire) {
            let (format, path) = (Arc::clone(format), path.to_owned());
            let is_last = self
                .database
                .run(move |conn| {
                    let name = path.display().to_string();
                    let (from, state) = place(conn, &name)?;
                    let part = LogPart::read(&*format, &path, from, state);
                    let Some(part) = part.map_err(|e| failed(&e))? else { return Ok(true) };
                    keep(conn, format.provider(), &name, &part)?;
                    Ok(part.is_last)
                })
                .await?;
            if is_last {
                break;
            }
        }
        Ok(())
    }
}

#[async_trait]
impl CliHistory for LocalCliHistory {
    fn read_news(&self, fresh: bool) {
        if let Ok(busy) = Arc::clone(&self.busy).try_lock_owned() {
            tokio::spawn(self.clone().read(busy, fresh));
        }
    }

    async fn status(&self) -> Result<CliHistoryStatus, PortError> {
        let read_at = self.read_at.load(Ordering::Acquire);
        let accounts = match &self.account {
            Some(own) => own.status().await?.into_iter().collect(),
            None => Vec::new(),
        };
        Ok(CliHistoryStatus {
            reading: self.busy.try_lock().is_err(),
            sessions: self.database.run(sessions).await?,
            read_at_unix_ms: (read_at > 0).then_some(read_at),
            accounts,
        })
    }

    async fn forget(&self) -> Result<(), PortError> {
        self.stop.store(true, Ordering::Release);
        let _busy = self.busy.lock().await;
        self.stop.store(false, Ordering::Release);
        self.read_at.store(0, Ordering::Release);
        if let Some(account) = &self.account {
            account.forget();
        }
        self.database.run(erase).await
    }
}
