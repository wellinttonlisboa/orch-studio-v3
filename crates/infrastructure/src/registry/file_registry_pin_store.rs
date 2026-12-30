//! [`FileRegistryPinStore`].

use std::sync::Arc;

use application::project::ports::ProjectRepository;
use application::registry::ports::RegistryPinStore;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{CommitSha, ItemKind, ItemPin, ItemSlug, ItemVersion, ProjectId};
use serde::{Deserialize, Serialize};

use crate::shared::safe_project_path::atomic_write;

/// Pins in `.code/registry/pins.toml`.
pub struct FileRegistryPinStore {
    projects: Arc<dyn ProjectRepository>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PinFile {
    #[serde(default)]
    pins: Vec<StoredPin>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredPin {
    kind: String,
    slug: String,
    version: String,
    commit: String,
}

impl FileRegistryPinStore {
    /// Store of `projects`.
    #[must_use]
    pub const fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    async fn path_of(&self, project_id: &ProjectId) -> Result<std::path::PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        Ok(std::path::Path::new(project.path().as_str())
            .join(".code")
            .join("registry")
            .join("pins.toml"))
    }
}

#[async_trait]
impl RegistryPinStore for FileRegistryPinStore {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<ItemPin>, PortError> {
        let path = self.path_of(project_id).await?;
        let parsed: PinFile = match tokio::fs::read_to_string(&path).await {
            Ok(text) => toml::from_str(&text)
                .map_err(|e| PortError::unreadable("registry.unreadable", e))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => PinFile::default(),
            Err(error) => return Err(PortError::Io(format!("read pins: {error}"))),
        };
        let mut pins = Vec::new();
        for row in parsed.pins {
            pins.push(ItemPin::new(
                ItemKind::parse(&row.kind).map_err(PortError::rejected)?,
                ItemSlug::new(row.slug).map_err(PortError::rejected)?,
                ItemVersion::new(row.version).map_err(PortError::rejected)?,
                CommitSha::new(row.commit).map_err(PortError::rejected)?,
            ));
        }
        Ok(pins)
    }

    async fn save(&self, project_id: &ProjectId, pin: &ItemPin) -> Result<(), PortError> {
        let mut pins = self.list(project_id).await?;
        pins.retain(|own| !(own.kind() == pin.kind() && own.slug() == pin.slug()));
        pins.push(pin.clone());
        write_pins(&self.path_of(project_id).await?, &pins).await
    }

    async fn remove(
        &self,
        project_id: &ProjectId,
        kind: ItemKind,
        slug: &ItemSlug,
    ) -> Result<(), PortError> {
        let mut pins = self.list(project_id).await?;
        pins.retain(|own| !(own.kind() == kind && own.slug() == slug));
        write_pins(&self.path_of(project_id).await?, &pins).await
    }
}

async fn write_pins(path: &std::path::Path, pins: &[ItemPin]) -> Result<(), PortError> {
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| PortError::Io(format!("mkdir pins: {e}")))?;
    }
    let file = PinFile {
        pins: pins
            .iter()
            .map(|pin| StoredPin {
                kind: pin.kind().as_str().to_owned(),
                slug: pin.slug().as_str().to_owned(),
                version: pin.version().as_str().to_owned(),
                commit: pin.commit().as_str().to_owned(),
            })
            .collect(),
    };
    let text = toml::to_string_pretty(&file)
        .map_err(|e| PortError::Repository(format!("encode pins: {e}")))?;
    atomic_write(path, text.as_bytes()).await
}
