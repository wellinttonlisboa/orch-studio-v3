use std::path::Path;

use async_trait::async_trait;
use orch_application::agent::ports::AgentHookInstaller;
use orch_application::shared::ports::PortError;
use orch_domain::{AgentKind, AgentKindSlug, InstalledHookFile, ProjectPath};
use serde_json::json;

use super::managed_hooks::ORCH_HOOK_TAG;
use crate::shared::safe_project_path::{create_parent_dirs, resolve_safe_relative_path};

const HOOK_PATH: &str = ".kiro/hooks/orch-studio-guardrail.json";

pub struct KiroHookInstaller {
    kind: AgentKind,
}

impl KiroHookInstaller {
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: AgentKind::new(AgentKindSlug::new("kiro").expect("slug"), "Kiro", 60)
                .expect("kind"),
        }
    }
}

impl Default for KiroHookInstaller {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl AgentHookInstaller for KiroHookInstaller {
    fn kind(&self) -> &AgentKind {
        &self.kind
    }

    async fn install_hooks(
        &self,
        project_root: &ProjectPath,
        orch_cli_command: &str,
    ) -> Result<Vec<InstalledHookFile>, PortError> {
        let root = Path::new(project_root.as_str());
        let path = resolve_safe_relative_path(root, HOOK_PATH)?;
        if path.is_file() {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
            if !text.contains(ORCH_HOOK_TAG) {
                return Err(PortError::Validation(
                    "refusing to overwrite unmanaged kiro hook file".into(),
                ));
            }
        }
        let body = json!({
            "tag": ORCH_HOOK_TAG,
            "command": orch_cli_command
        });
        create_parent_dirs(&path)?;
        std::fs::write(
            &path,
            serde_json::to_vec_pretty(&body).map_err(|e| PortError::Io(e.to_string()))?,
        )
        .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
        Ok(vec![InstalledHookFile::new(
            HOOK_PATH.to_owned(),
            orch_domain::InstalledHookAction::Installed,
        )])
    }

    async fn remove_hooks(
        &self,
        project_root: &ProjectPath,
    ) -> Result<Vec<InstalledHookFile>, PortError> {
        let path = resolve_safe_relative_path(Path::new(project_root.as_str()), HOOK_PATH)?;
        if !path.is_file() {
            return Ok(vec![InstalledHookFile::new(
                HOOK_PATH.to_owned(),
                orch_domain::InstalledHookAction::Unchanged,
            )]);
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        if !text.contains(ORCH_HOOK_TAG) {
            return Ok(vec![InstalledHookFile::new(
                HOOK_PATH.to_owned(),
                orch_domain::InstalledHookAction::Unchanged,
            )]);
        }
        std::fs::remove_file(&path)
            .map_err(|e| PortError::Io(format!("remove {}: {e}", path.display())))?;
        Ok(vec![InstalledHookFile::new(
            HOOK_PATH.to_owned(),
            orch_domain::InstalledHookAction::Removed,
        )])
    }

    async fn inspect_hooks(&self, project_root: &ProjectPath) -> Result<bool, PortError> {
        let path = resolve_safe_relative_path(Path::new(project_root.as_str()), HOOK_PATH)?;
        if !path.is_file() {
            return Ok(false);
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        Ok(text.contains(ORCH_HOOK_TAG))
    }
}
