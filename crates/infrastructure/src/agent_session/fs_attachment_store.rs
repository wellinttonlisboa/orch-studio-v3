//! [`FsAttachmentStore`].

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use application::agent_session::ports::AttachmentStore;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::AgentSessionId;
use sha2::{Digest, Sha256};

/// Files that came with the messages, one folder for each conversation.
pub struct FsAttachmentStore {
    folder: PathBuf,
}

impl FsAttachmentStore {
    /// Works in the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { folder: config_dir.join("attachments") }
    }

    fn folder_of(&self, session_id: &AgentSessionId) -> Result<PathBuf, PortError> {
        Ok(self.folder.join(plain(session_id.as_str())?))
    }
}

/// A name that cannot leave its folder.
fn plain(name: &str) -> Result<&str, PortError> {
    let known = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if name.is_empty() || !name.chars().all(known) {
        return Err(not_found());
    }
    Ok(name)
}

fn not_found() -> PortError {
    PortError::missing("attachment.not_found", "")
}

fn failed(error: &std::io::Error) -> PortError {
    PortError::Io(format!("attachments: {error}"))
}

#[async_trait]
impl AttachmentStore for FsAttachmentStore {
    async fn keep(&self, session_id: &AgentSessionId, bytes: Vec<u8>) -> Result<String, PortError> {
        let folder = self.folder_of(session_id)?;
        tokio::fs::create_dir_all(&folder).await.map_err(|e| failed(&e))?;
        // The same file twice is kept once.
        let id = format!("{:x}", Sha256::digest(&bytes));
        let place = folder.join(&id);
        if !place.exists() {
            let whole = folder.join(format!("{id}.part"));
            tokio::fs::write(&whole, bytes).await.map_err(|e| failed(&e))?;
            tokio::fs::rename(whole, place).await.map_err(|e| failed(&e))?;
        }
        Ok(id)
    }

    async fn read(&self, session_id: &AgentSessionId, id: &str) -> Result<Vec<u8>, PortError> {
        tokio::fs::read(self.place(session_id, id)?).await.map_err(|error| match error.kind() {
            ErrorKind::NotFound => not_found(),
            _ => failed(&error),
        })
    }

    fn place(&self, session_id: &AgentSessionId, id: &str) -> Result<String, PortError> {
        Ok(self.folder_of(session_id)?.join(plain(id)?).display().to_string())
    }

    async fn forget(&self, session_id: &AgentSessionId) -> Result<(), PortError> {
        match tokio::fs::remove_dir_all(self.folder_of(session_id)?).await {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(failed(&error)),
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::FsAttachmentStore;
    use application::agent_session::ports::AttachmentStore;
    use domain::AgentSessionId;

    #[tokio::test]
    async fn files_go_away_with_their_conversation() {
        let dir = tempfile::tempdir().expect("dir");
        let store = FsAttachmentStore::new(dir.path());
        let own = AgentSessionId::new("one").expect("id");
        let other = AgentSessionId::new("two").expect("id");
        let id = store.keep(&own, b"words".to_vec()).await.expect("keep");
        assert_eq!(store.keep(&own, b"words".to_vec()).await.expect("again"), id);
        assert_eq!(store.read(&own, &id).await.expect("read"), b"words");
        assert!(store.read(&other, &id).await.is_err());
        assert!(store.read(&own, "../two/x").await.is_err());
        store.forget(&own).await.expect("forget");
        store.forget(&own).await.expect("nothing is left to forget");
        assert!(store.read(&own, &id).await.is_err());
    }
}
