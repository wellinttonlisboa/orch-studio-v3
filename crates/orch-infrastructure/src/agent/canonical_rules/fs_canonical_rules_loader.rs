//! Filesystem canonical rules loader.

use std::path::Path;

use async_trait::async_trait;
use orch_application::agent::ports::CanonicalRulesLoader;
use orch_application::project::ports::ProjectRepository;
use orch_application::shared::ports::PortError;
use orch_domain::{CanonicalProjectRules, ProjectId};

/// Reads `AGENTS.md` and `.orch-v3/knowledge/rules/*.md` for a project.
pub struct FsCanonicalRulesLoader {
    projects: std::sync::Arc<dyn ProjectRepository>,
}

impl FsCanonicalRulesLoader {
    /// Creates the loader.
    #[must_use]
    pub fn new(projects: std::sync::Arc<dyn ProjectRepository>) -> Self {
        Self { projects }
    }
}

#[async_trait]
impl CanonicalRulesLoader for FsCanonicalRulesLoader {
    async fn load(&self, project_id: &ProjectId) -> Result<CanonicalProjectRules, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Validation("project not found".to_owned()))?;
        let root = std::path::Path::new(project.path().as_str());
        let mut body = String::new();
        let agents_md = root.join("AGENTS.md");
        if agents_md.is_file() {
            let content = std::fs::read_to_string(&agents_md)
                .map_err(|e| PortError::Io(format!("read AGENTS.md: {e}")))?;
            body.push_str(&content);
        }
        append_rule_files(root, &mut body)?;
        if body.trim().is_empty() {
            return Err(PortError::Validation(
                "AGENTS.md or .orch-v3/knowledge/rules/*.md is required for rule sync".to_owned(),
            ));
        }
        Ok(CanonicalProjectRules::new(body))
    }
}

fn append_rule_files(root: &Path, body: &mut String) -> Result<(), PortError> {
    let rules_dir = root.join(".orch-v3/knowledge/rules");
    if !rules_dir.is_dir() {
        return Ok(());
    }
    let mut entries: Vec<_> = std::fs::read_dir(&rules_dir)
        .map_err(|e| PortError::Io(format!("read rules dir: {e}")))?
        .filter_map(std::result::Result::ok)
        .collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            let content = std::fs::read_to_string(&path)
                .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
            body.push_str("\n\n---\n\n");
            body.push_str(&content);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::FsCanonicalRulesLoader;
    use async_trait::async_trait;
    use orch_application::agent::ports::CanonicalRulesLoader;
    use orch_application::project::ports::ProjectRepository;
    use orch_application::shared::ports::PortError;
    use orch_domain::{DisplayName, Project, ProjectId, ProjectPath};
    use tempfile::TempDir;

    struct StubProjects {
        project: Project,
    }

    #[async_trait]
    impl ProjectRepository for StubProjects {
        async fn list(&self) -> Result<Vec<Project>, PortError> {
            Ok(vec![self.project.clone()])
        }

        async fn find_by_id(&self, id: &ProjectId) -> Result<Option<Project>, PortError> {
            Ok((self.project.id() == id).then(|| self.project.clone()))
        }

        async fn save(&self, _project: &Project) -> Result<(), PortError> {
            Ok(())
        }

        async fn remove(&self, _id: &ProjectId) -> Result<(), PortError> {
            Ok(())
        }
    }

    #[tokio::test]
    async fn loads_rules_only_without_agents_md() {
        let dir = TempDir::new().expect("tempdir");
        let rules = dir.path().join(".orch-v3/knowledge/rules");
        std::fs::create_dir_all(&rules).expect("mkdir");
        std::fs::write(rules.join("only.md"), "Rules only body").expect("write");
        let id = ProjectId::new("proj").expect("id");
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path"),
        )
        .expect("project");
        let loader = FsCanonicalRulesLoader::new(std::sync::Arc::new(StubProjects { project }));
        let loaded = loader.load(&id).await.expect("load");
        assert!(loaded.body().contains("Rules only body"));
    }

    #[tokio::test]
    async fn merges_agents_md_and_rule_files() {
        let dir = TempDir::new().expect("tempdir");
        std::fs::write(dir.path().join("AGENTS.md"), "# Agents").expect("write");
        let rules = dir.path().join(".orch-v3/knowledge/rules");
        std::fs::create_dir_all(&rules).expect("mkdir");
        std::fs::write(rules.join("extra.md"), "Extra").expect("write");
        let id = ProjectId::new("proj").expect("id");
        let project = Project::with_default_catalog(
            id.clone(),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path"),
        )
        .expect("project");
        let loader = FsCanonicalRulesLoader::new(std::sync::Arc::new(StubProjects { project }));
        let rules = loader.load(&id).await.expect("load");
        assert!(rules.body().contains("# Agents"));
        assert!(rules.body().contains("Extra"));
    }
}
