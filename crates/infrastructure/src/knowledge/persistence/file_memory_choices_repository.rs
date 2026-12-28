//! [`FileMemoryChoicesRepository`].

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use application::knowledge::ports::MemoryChoicesRepository;
use application::shared::ports::PortError;
use domain::{AgentKindSlug, LearnMode, MemoryChoices, ProjectId, SubjectReader};
use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;

use crate::shared::safe_project_path::atomic_write;

const FILE: &str = "memory-choices.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Choices {
    general: Stored,
    projects: BTreeMap<String, Stored>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Stored {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    remember: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    learn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subjects: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    subjects_cli: Option<String>,
}

/// The choices of every project in one file of the configuration folder.
pub struct FileMemoryChoicesRepository {
    path: PathBuf,
    /// Held from the reading to the writing of a change.
    changing: Mutex<()>,
}

impl FileMemoryChoicesRepository {
    /// Uses the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { path: config_dir.join(FILE), changing: Mutex::default() }
    }

    async fn read(&self) -> Result<Choices, PortError> {
        let failed = |e: &dyn std::fmt::Display| PortError::Repository(format!("{FILE}: {e}"));
        match tokio::fs::read(&self.path).await {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| failed(&e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Choices::default()),
            Err(e) => Err(failed(&e)),
        }
    }
}

#[async_trait::async_trait]
impl MemoryChoicesRepository for FileMemoryChoicesRepository {
    async fn load(&self, project_id: Option<&ProjectId>) -> Result<MemoryChoices, PortError> {
        let all = self.read().await?;
        let own = project_id
            .map_or(all.general, |id| all.projects.get(id.as_str()).cloned().unwrap_or_default());
        let learn = own.learn.and_then(|own| LearnMode::parse(&own).ok());
        let subjects = own.subjects.and_then(|own| SubjectReader::parse(&own).ok());
        let subjects_cli = own.subjects_cli.and_then(|own| AgentKindSlug::new(own).ok());
        Ok(MemoryChoices { remember: own.remember, learn, subjects, subjects_cli })
    }

    async fn save(
        &self,
        project_id: Option<&ProjectId>,
        choices: MemoryChoices,
    ) -> Result<(), PortError> {
        let learn = choices.learn.map(|own| own.as_str().to_owned());
        let subjects = choices.subjects.map(|own| own.as_str().to_owned());
        let subjects_cli = choices.subjects_cli.map(|own| own.as_str().to_owned());
        let own = Stored { remember: choices.remember, learn, subjects, subjects_cli };
        let _changing = self.changing.lock().await;
        let mut all = self.read().await?;
        match project_id {
            None => all.general = own,
            Some(id) => {
                all.projects.insert(id.as_str().to_owned(), own);
                all.projects.retain(|_, own| *own != Stored::default());
            }
        }
        let bytes = serde_json::to_vec_pretty(&all)
            .map_err(|e| PortError::Repository(format!("{FILE}: {e}")))?;
        atomic_write(&self.path, &bytes).await
    }
}
