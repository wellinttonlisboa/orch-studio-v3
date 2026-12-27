//! [`FileConversationDefaultsRepository`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use application::settings::ports::ConversationDefaultsRepository;
use application::shared::ports::PortError;
use domain::{AgentKindSlug, ConversationDefaults, PermissionCeiling, ProjectId, SeparateCopy};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::shared::safe_project_path::{atomic_write, guard_persistence_file_path};

const FILE_NAME: &str = "conversation-defaults.json";

/// The choices of every project in one file of the configuration folder.
pub struct FileConversationDefaultsRepository {
    path: PathBuf,
    /// Held from the reading to the writing of a change.
    changing: Mutex<()>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct File {
    general: Stored,
    projects: BTreeMap<String, Stored>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    #[serde(skip_serializing_if = "Option::is_none")]
    provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    permission: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    separate_copy: Option<String>,
}

impl FileConversationDefaultsRepository {
    /// Uses the configuration folder.
    #[must_use]
    pub fn new(config_dir: &std::path::Path) -> Self {
        Self { path: config_dir.join(FILE_NAME), changing: Mutex::new(()) }
    }

    async fn read(&self) -> Result<File, PortError> {
        guard_persistence_file_path(&self.path, "conversation defaults")?;
        let failed = |e: &dyn std::fmt::Display| PortError::Repository(format!("{FILE_NAME}: {e}"));
        match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| failed(&e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(File::default()),
            Err(e) => Err(failed(&e)),
        }
    }
}

#[async_trait::async_trait]
impl ConversationDefaultsRepository for FileConversationDefaultsRepository {
    async fn load(
        &self,
        project_id: Option<&ProjectId>,
    ) -> Result<ConversationDefaults, PortError> {
        let mut file = self.read().await?;
        let own = match project_id {
            None => file.general,
            Some(id) => file.projects.remove(id.as_str()).unwrap_or_default(),
        };
        // One that a later version wrote is no choice for this one.
        Ok(ConversationDefaults {
            provider: own.provider.and_then(|raw| AgentKindSlug::new(raw).ok()),
            permission: own.permission.and_then(|raw| PermissionCeiling::from_str_token(&raw).ok()),
            separate_copy: own.separate_copy.and_then(|raw| SeparateCopy::parse(&raw)),
        })
    }

    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        defaults: &ConversationDefaults,
    ) -> Result<(), PortError> {
        let own = Stored {
            provider: defaults.provider.as_ref().map(|own| own.as_str().to_owned()),
            permission: defaults.permission.map(|own| own.as_str().to_owned()),
            separate_copy: defaults.separate_copy.map(|own| own.as_str().to_owned()),
        };
        let _changing = self.changing.lock().await;
        let mut file = self.read().await?;
        match project_id {
            None => file.general = own,
            Some(id) if own == Stored::default() => {
                file.projects.remove(id.as_str());
            }
            Some(id) => {
                file.projects.insert(id.as_str().to_owned(), own);
            }
        }
        let bytes = serde_json::to_vec_pretty(&file)
            .map_err(|e| PortError::Repository(format!("{FILE_NAME}: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}
