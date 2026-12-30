//! [`FsRegistryMaterializer`].

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use application::project::ports::{ProjectRepository, TrustedCommands};
use application::registry::ports::RegistryMaterializer;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{EffectiveItem, ItemKind, ProjectId, executable_may_run};
use serde_json::{Value, json};

use super::managed_section::{is_managed_or_empty, upsert_managed_section};
use crate::shared::safe_project_path::atomic_write;

/// Writes the effective set into the project.
pub struct FsRegistryMaterializer {
    projects: Arc<dyn ProjectRepository>,
    trusted: Arc<dyn TrustedCommands>,
}

impl FsRegistryMaterializer {
    /// Materializer of `projects`. Untrusted hooks are written but not enabled.
    #[must_use]
    pub const fn new(
        projects: Arc<dyn ProjectRepository>,
        trusted: Arc<dyn TrustedCommands>,
    ) -> Self {
        Self { projects, trusted }
    }

    async fn root_of(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::missing("project.not_found", project_id.as_str()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }
}

async fn write_if_safe(path: &Path, contents: &str) -> Result<(), PortError> {
    if let Ok(existing) = tokio::fs::read_to_string(path).await {
        if !is_managed_or_empty(&existing) && !existing.contains(super::managed_section::BEGIN) {
            return Ok(());
        }
        let next = upsert_managed_section(&existing, contents);
        return atomic_write(path, next.as_bytes()).await;
    }
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| PortError::Io(format!("mkdir materialize: {e}")))?;
    }
    let wrapped = upsert_managed_section("", contents);
    atomic_write(path, wrapped.as_bytes()).await
}

#[async_trait]
impl RegistryMaterializer for FsRegistryMaterializer {
    async fn materialize(
        &self,
        project_id: &ProjectId,
        items: &[EffectiveItem],
    ) -> Result<(), PortError> {
        let root = self.root_of(project_id).await?;
        let mut skill_index = String::from("# Registry skills\n\n");
        let mut rule_index = String::from("# Registry rules\n\n");
        let mut agents = String::from("## Registry\n\n");
        let mut hook_commands = Vec::new();

        for effective in items {
            let item = effective.item();
            match item.kind() {
                ItemKind::Skill => {
                    let path = root
                        .join(".claude")
                        .join("skills")
                        .join(item.slug().as_str())
                        .join("SKILL.md");
                    let body = format!(
                        "---\nname: {}\ndescription: {}\n---\n{}",
                        item.slug().as_str(),
                        item.description(),
                        item.body()
                    );
                    write_if_safe(&path, &body).await?;
                    let _ = writeln!(
                        skill_index,
                        "- {} ({})",
                        item.slug().as_str(),
                        item.version().as_str()
                    );
                    let _ = writeln!(
                        agents,
                        "- skill `{}`: {}",
                        item.slug().as_str(),
                        item.description()
                    );
                }
                ItemKind::Rule => {
                    let path = root
                        .join(".cursor")
                        .join("rules")
                        .join(format!("{}.mdc", item.slug().as_str()));
                    write_if_safe(&path, item.body()).await?;
                    let _ = writeln!(rule_index, "- {}", item.slug().as_str());
                    let _ = writeln!(agents, "- rule `{}`", item.slug().as_str());
                }
                ItemKind::Hook => {
                    if let Some(command) = item.executable() {
                        let keys = item
                            .content_hash()
                            .map_or_else(Vec::new, |hash| vec![hash.trust_key()]);
                        let trusted = if keys.is_empty() {
                            true
                        } else {
                            self.trusted
                                .are_trusted(project_id, &keys)
                                .await?
                                .first()
                                .copied()
                                .unwrap_or(false)
                        };
                        if trusted && executable_may_run(item, &keys) {
                            hook_commands.push(command.to_owned());
                        }
                    }
                    let _ = writeln!(agents, "- hook `{}`", item.slug().as_str());
                }
                ItemKind::Workflow | ItemKind::Profile => {
                    let _ =
                        writeln!(agents, "- {} `{}`", item.kind().as_str(), item.slug().as_str());
                }
            }
        }

        write_if_safe(&root.join(".claude").join("skills").join("REGISTRY.md"), &skill_index)
            .await?;
        write_if_safe(&root.join(".cursor").join("rules").join("REGISTRY.mdc"), &rule_index)
            .await?;

        let agents_path = root.join("AGENTS.md");
        let existing = tokio::fs::read_to_string(&agents_path).await.unwrap_or_default();
        let next = upsert_managed_section(&existing, agents.trim_end());
        atomic_write(&agents_path, next.as_bytes()).await?;

        let settings_path = root.join(".claude").join("settings.json");
        let mut settings: Value = tokio::fs::read_to_string(&settings_path).await.map_or_else(
            |_| json!({}),
            |text| serde_json::from_str(&text).unwrap_or_else(|_| json!({})),
        );
        let hooks = settings
            .as_object_mut()
            .map(|object| object.entry("hooks").or_insert_with(|| json!({})));
        if let Some(object) = hooks.and_then(Value::as_object_mut) {
            object.insert(
                "codeStudioRegistry".to_owned(),
                json!(
                    hook_commands
                        .iter()
                        .map(|command| json!({ "command": command }))
                        .collect::<Vec<_>>()
                ),
            );
        }
        if let Some(parent) = settings_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| PortError::Io(format!("mkdir .claude: {e}")))?;
        }
        let encoded = serde_json::to_vec_pretty(&settings)
            .map_err(|e| PortError::Repository(format!("encode settings: {e}")))?;
        atomic_write(&settings_path, &encoded).await?;
        Ok(())
    }
}
