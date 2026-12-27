//! [`FileMemoryRepository`].

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::knowledge::ports::MemoryRepository;
use application::project::ports::ProjectRepository;
use application::shared::ports::PortError;
use domain::{AgentRunOwner, Memory, MemoryId, MemoryKind, MemoryOwner, PROJECT_DIR, ProjectId};
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;
use tracing::warn;

use super::knowledge_file_schema::StoredMemory;
use crate::shared::safe_project_path::atomic_write;

/// In the configuration folder, by project.
const PERSON_FILE: &str = "memories.json";

type PersonMemories = BTreeMap<String, Vec<StoredMemory>>;

/// Memories of the team in the repository, one file for each, and the ones of the person on this
/// computer.
pub struct FileMemoryRepository {
    projects: Arc<dyn ProjectRepository>,
    person: PathBuf,
    /// Held from the reading to the writing of a change.
    changing: Mutex<()>,
}

fn failed(path: &Path, error: impl std::fmt::Display) -> PortError {
    PortError::Repository(format!("{}: {error}", path.display()))
}

fn stored(own: &Memory) -> StoredMemory {
    StoredMemory {
        id: own.id().as_str().to_owned(),
        kind: own.kind().as_str().to_owned(),
        text: own.text().to_owned(),
        title: String::new(),
        content: String::new(),
        origin: own.origin().map(AgentRunOwner::key),
        created_at_unix_ms: own.created_at_unix_ms(),
        updated_at_unix_ms: own.updated_at_unix_ms(),
    }
}

/// One that somebody broke by hand is told in the log, and the others stay.
fn restored(row: StoredMemory, owner: MemoryOwner) -> Option<Memory> {
    let text =
        if row.text.is_empty() { format!("{}\n{}", row.title, row.content) } else { row.text };
    let kind = MemoryKind::parse(&row.kind).unwrap_or(MemoryKind::Fact);
    let times = (row.created_at_unix_ms, row.updated_at_unix_ms);
    let own = MemoryId::new(row.id.as_str())
        .and_then(|id| Memory::restore(id, owner, kind, &text, times))
        .map(|own| own.learned_in(row.origin.as_deref().and_then(AgentRunOwner::from_key)));
    own.inspect_err(|error| warn!(id = row.id, %error, "a memory cannot be used")).ok()
}

async fn read<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, PortError> {
    match tokio::fs::read(path).await {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|e| failed(path, e)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(failed(path, e)),
    }
}

impl FileMemoryRepository {
    /// Creates the repository.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>, config_dir: &Path) -> Self {
        Self { projects, person: config_dir.join(PERSON_FILE), changing: Mutex::default() }
    }

    /// `.code` of a project.
    async fn project_dir(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self.projects.find_by_id(project_id).await?;
        let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
        Ok(Path::new(project.path().as_str()).join(PROJECT_DIR))
    }

    async fn team_folder(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        Ok(self.project_dir(project_id).await?.join("knowledge").join("memories"))
    }

    async fn of_team(&self, project_id: &ProjectId) -> Result<Vec<Memory>, PortError> {
        let folder = self.team_folder(project_id).await?;
        let mut files = match tokio::fs::read_dir(&folder).await {
            Ok(files) => files,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(failed(&folder, e)),
        };
        let mut all = Vec::new();
        while let Some(file) = files.next_entry().await.map_err(|e| failed(&folder, e))? {
            let path = file.path();
            if path.extension().is_none_or(|own| own != "json") {
                continue;
            }
            match read::<StoredMemory>(&path).await {
                Ok(row) => all.extend(row.and_then(|own| restored(own, MemoryOwner::Team))),
                Err(error) => warn!(%error, "a memory cannot be read"),
            }
        }
        Ok(all)
    }

    async fn change_person(
        &self,
        project_id: &ProjectId,
        change: impl FnOnce(&mut Vec<StoredMemory>) + Send,
    ) -> Result<(), PortError> {
        let _changing = self.changing.lock().await;
        let mut all: PersonMemories = read(&self.person).await?.unwrap_or_default();
        change(all.entry(project_id.as_str().to_owned()).or_default());
        all.retain(|_, own| !own.is_empty());
        let bytes = serde_json::to_vec_pretty(&all).map_err(|e| failed(&self.person, e))?;
        atomic_write(&self.person, &bytes).await
    }

    async fn leave_team(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        let path = self.team_folder(project_id).await?.join(format!("{}.json", id.as_str()));
        match tokio::fs::remove_file(&path).await {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(failed(&path, e)),
            _ => Ok(()),
        }
    }

    async fn leave_person(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        let all: PersonMemories = read(&self.person).await?.unwrap_or_default();
        let has = |own: &Vec<StoredMemory>| own.iter().any(|own| own.id == id.as_str());
        if !all.get(project_id.as_str()).is_some_and(has) {
            return Ok(());
        }
        self.change_person(project_id, |own| own.retain(|own| own.id != id.as_str())).await
    }
}

#[async_trait::async_trait]
impl MemoryRepository for FileMemoryRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<Memory>, PortError> {
        let mut all = self.of_team(project_id).await?;
        let person: PersonMemories = read(&self.person).await?.unwrap_or_default();
        let person = person.into_iter().filter(|(id, _)| id == project_id.as_str());
        let person = person.flat_map(|(_, own)| own);
        all.extend(person.filter_map(|own| restored(own, MemoryOwner::Person)));
        all.sort_by_key(|own| (Reverse(own.created_at_unix_ms()), own.id().as_str().to_owned()));
        Ok(all)
    }

    async fn save(&self, project_id: &ProjectId, memory: &Memory) -> Result<(), PortError> {
        let row = stored(memory);
        let project = self.project_dir(project_id).await?;
        match memory.owner() {
            MemoryOwner::Team => {
                if !project.is_dir() {
                    let subject = String::new();
                    return Err(PortError::Refused { code: "project.not_prepared", subject });
                }
                let folder = self.team_folder(project_id).await?;
                tokio::fs::create_dir_all(&folder).await.map_err(|e| failed(&folder, e))?;
                let path = folder.join(format!("{}.json", row.id));
                let mut bytes = serde_json::to_vec_pretty(&row).map_err(|e| failed(&path, e))?;
                bytes.push(b'\n');
                atomic_write(&path, &bytes).await?;
                self.leave_person(project_id, memory.id()).await
            }
            MemoryOwner::Person => {
                let put =
                    |all: &mut Vec<StoredMemory>| match all.iter_mut().find(|own| own.id == row.id)
                    {
                        Some(own) => *own = row,
                        None => all.push(row),
                    };
                self.change_person(project_id, put).await?;
                self.leave_team(project_id, memory.id()).await
            }
        }
    }

    async fn delete(&self, project_id: &ProjectId, id: &MemoryId) -> Result<(), PortError> {
        self.leave_team(project_id, id).await?;
        self.leave_person(project_id, id).await
    }
}
