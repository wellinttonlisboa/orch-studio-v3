//! File-backed [`CardSpecScaffolder`].

use std::path::Path;
use std::sync::Arc;

use orch_application::board::ports::CardSpecScaffolder;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{Card, ProjectId};

use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

/// Writes starter spec artifacts under each project's `.orch-v3/specs/` tree.
pub struct FileCardSpecScaffolder {
    projects: Arc<dyn ProjectRepository>,
}

impl FileCardSpecScaffolder {
    /// Creates the adapter with project path lookup.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }

    fn spec_md_body(card: &Card) -> String {
        format!(
            "# {title}\n\n\
             - **Card ID:** `{id}`\n\
             - **Type:** {card_type}\n\
             - **Size:** {card_size}\n\n\
             ## Description\n\n\
             {description}\n\n\
             ## Acceptance criteria\n\n\
             - [ ] Define measurable acceptance criteria\n",
            title = card.title(),
            id = card.id().as_str(),
            card_type = card.card_type().as_str(),
            card_size = card.card_size().as_str(),
            description = if card.description().trim().is_empty() {
                "_Add context for agents and reviewers._"
            } else {
                card.description()
            },
        )
    }
}

#[async_trait::async_trait]
impl CardSpecScaffolder for FileCardSpecScaffolder {
    async fn scaffold_new_card(
        &self,
        project_id: &ProjectId,
        card: &Card,
    ) -> Result<(), PortError> {
        let project = self.projects.find_by_id(project_id).await?.ok_or_else(|| {
            PortError::Repository("project not found for spec scaffold".to_owned())
        })?;
        let root = Path::new(project.path().as_str());
        let spec_relative = format!("{}/spec.md", card.spec_dir());
        let spec_path = resolve_safe_relative_path(root, &spec_relative)?;
        create_parent_dirs(&spec_path)?;
        let body = Self::spec_md_body(card);
        tokio::fs::write(&spec_path, body.as_bytes())
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", spec_path.display())))
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{
        Card, CardId, CardSize, CardType, CreateCardParams, DisplayName, Project, ProjectId,
        ProjectPath,
    };

    use super::*;
    use crate::project::persistence::SqliteProjectRepository;
    use crate::shared::database::Database;

    #[tokio::test]
    async fn scaffolds_spec_md_under_orch_v3() {
        let dir = tempfile::tempdir().expect("temp");
        let config = dir.path().join("cfg");
        let ws = dir.path().join("ws");
        tokio::fs::create_dir_all(&ws).await.expect("ws");
        let projects = Arc::new(SqliteProjectRepository::new(Database::in_dir(&config)));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(ws.to_string_lossy()).expect("path"),
        )
        .expect("project");
        projects.save(&project).await.expect("save");
        let card = Card::create(CreateCardParams {
            id: CardId::new("card-99").expect("id"),
            title: "Typed card".to_owned(),
            description: None,
            card_type: CardType::Bug,
            card_size: CardSize::Large,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card");
        let scaffolder = FileCardSpecScaffolder::new(projects);
        scaffolder.scaffold_new_card(project.id(), &card).await.expect("scaffold");
        let spec_path = ws.join(".orch-v3/specs/card-99/spec.md");
        let body = tokio::fs::read_to_string(&spec_path).await.expect("read");
        assert!(body.contains("Typed card"));
        assert!(body.contains("`bug`") || body.contains("bug"));
    }
}
