//! Filesystem [`OrchProjectGitPolicyWriter`].

use std::path::Path;

use orch_application::project::ports::OrchProjectGitPolicyWriter;
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectGitPolicy, ProjectPath};
use toml::Value;

const ORCH_DIR: &str = ".orch-v3";
const PROJECT_TOML: &str = "project.toml";

/// Merges git policy into `.orch-v3/project.toml`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FsOrchProjectGitPolicyWriter;

impl FsOrchProjectGitPolicyWriter {
    fn git_table(policy: &ProjectGitPolicy) -> Value {
        let mut card_base = toml::map::Map::new();
        for (kind, branch) in policy.card_base_branches() {
            card_base.insert(kind.clone(), Value::String(branch.clone()));
        }
        let mut table = toml::map::Map::new();
        table
            .insert("default_remote".to_owned(), Value::String(policy.default_remote().to_owned()));
        table.insert(
            "default_base_branch".to_owned(),
            Value::String(policy.default_base_branch().to_owned()),
        );
        table.insert("card_base_branches".to_owned(), Value::Table(card_base));
        if let Some(prefix) = policy.branch_prefix() {
            table.insert("branch_prefix".to_owned(), Value::String(prefix.to_owned()));
        }
        if let Some(template) = policy.branch_naming_template() {
            table.insert("branch_naming".to_owned(), Value::String(template.to_owned()));
        }
        Value::Table(table)
    }

    async fn read_document(path: &Path) -> Result<Value, PortError> {
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| PortError::Validation(format!("read {}: {e}", path.display())))?;
        let text = String::from_utf8(bytes)
            .map_err(|e| PortError::Validation(format!("project.toml is not utf-8: {e}")))?;
        toml::from_str(&text)
            .map_err(|e| PortError::Validation(format!("invalid project.toml: {e}")))
    }
}

#[async_trait::async_trait]
impl OrchProjectGitPolicyWriter for FsOrchProjectGitPolicyWriter {
    async fn write_git_policy(
        &self,
        root: &ProjectPath,
        policy: &ProjectGitPolicy,
    ) -> Result<(), PortError> {
        let path = Path::new(root.as_str()).join(ORCH_DIR).join(PROJECT_TOML);
        let mut document = Self::read_document(&path).await?;
        let Value::Table(ref mut table) = document else {
            return Err(PortError::Validation("project.toml root must be a table".to_owned()));
        };
        table.insert("git".to_owned(), Self::git_table(policy));
        let serialized = toml::to_string_pretty(&document)
            .map_err(|e| PortError::Validation(format!("serialize project.toml: {e}")))?;
        tokio::fs::write(&path, serialized)
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
        Ok(())
    }
}
