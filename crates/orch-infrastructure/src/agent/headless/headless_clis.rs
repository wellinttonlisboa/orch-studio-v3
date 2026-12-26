//! [`HeadlessClis`].

use orch_application::shared::ports::PortError;

use super::HeadlessCli;
use super::claude_code::ClaudeCodeHeadless;
use super::codex_cli::CodexCliHeadless;
use super::cursor_cli::CursorCliHeadless;
use super::gemini_cli::GeminiCliHeadless;
use super::generic::GenericHeadless;
use super::kiro::KiroHeadless;
use super::open_code::OpenCodeHeadless;

/// Headless support of every built-in provider.
pub struct HeadlessClis {
    clis: Vec<Box<dyn HeadlessCli>>,
}

impl HeadlessClis {
    pub fn builtin() -> Self {
        Self {
            clis: vec![
                Box::new(ClaudeCodeHeadless),
                Box::new(CodexCliHeadless),
                Box::new(CursorCliHeadless),
                Box::new(GeminiCliHeadless),
                Box::new(GenericHeadless),
                Box::new(KiroHeadless),
                Box::new(OpenCodeHeadless),
            ],
        }
    }

    /// Fails for an unknown provider rather than guess a command line.
    pub fn find(&self, provider_slug: &str) -> Result<&dyn HeadlessCli, PortError> {
        self.clis
            .iter()
            .find(|cli| cli.provider_slug() == provider_slug)
            .map(AsRef::as_ref)
            .ok_or_else(|| {
                PortError::Validation(format!("agent.no_headless_mode: {provider_slug}"))
            })
    }
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use orch_application::agent::ports::AgentRegistry;
    use orch_domain::{
        AgentExecutionSettings, AgentKindSlug, AgentProfile, AgentProfileId, AgentProfileParams,
        AgentProfileSlug, AgentTask, ModelEntry, ModelId, PermissionCeiling, ProviderModelCatalog,
        ReasoningEffort, StageBinding,
    };

    use super::HeadlessClis;
    use crate::agent::{
        BuiltinAgentRegistry, CapabilityProbeCache, DetectionServices, SearchPathResolver,
    };
    use crate::system::SystemClock;

    const CEILINGS: [PermissionCeiling; 3] = [
        PermissionCeiling::ReadOnly,
        PermissionCeiling::WorkspaceWrite,
        PermissionCeiling::ApprovalRequired,
    ];

    fn task(provider: &str, ceiling: PermissionCeiling) -> AgentTask {
        let provider_id = AgentKindSlug::new(provider).expect("provider");
        let model_id = ModelId::new("some-model").expect("model");
        let catalog = ProviderModelCatalog::new(
            provider_id.clone(),
            provider,
            vec![ModelEntry::new(model_id.clone(), "m", vec![ReasoningEffort::High])],
        );
        let profile = AgentProfile::from_params(AgentProfileParams {
            id: AgentProfileId::new("p").expect("id"),
            slug: AgentProfileSlug::new("p").expect("slug"),
            name: "p".to_owned(),
            role: "p".to_owned(),
            provider_id,
            model_id,
            reasoning_effort: ReasoningEffort::High,
            permission_ceiling: ceiling,
            stage_bindings: vec![StageBinding::Implement],
            skill_ids: vec![],
            allowed_mcp_servers: vec![],
            system_instructions: Some("be brief".to_owned()),
            is_builtin: false,
        })
        .expect("profile");
        AgentTask {
            provider_slug: provider.to_owned(),
            prompt: "do it".to_owned(),
            settings: AgentExecutionSettings::for_profile(&profile, Some(&catalog)),
        }
    }

    fn line(provider: &str, program: &str, ceiling: PermissionCeiling) -> String {
        let clis = HeadlessClis::builtin();
        let invocation = clis
            .find(provider)
            .expect("provider")
            .invocation(Path::new(program), &task(provider, ceiling));
        let stdin = invocation.stdin.map(|text| format!(" < {text}")).unwrap_or_default();
        format!("{}{stdin}", invocation.args.join(" "))
    }

    #[test]
    fn every_registered_provider_has_a_headless_cli() {
        let registry = BuiltinAgentRegistry::new(Arc::new(DetectionServices {
            search_path: Arc::new(SearchPathResolver::new()),
            capability_cache: Arc::new(CapabilityProbeCache::with_config_dir(PathBuf::from("."))),
            clock: Arc::new(SystemClock),
        }));
        let clis = HeadlessClis::builtin();
        for provider in registry.providers() {
            let slug = provider.kind().slug().as_str();
            assert!(clis.find(slug).is_ok(), "{slug}");
        }
        assert!(clis.find("unknown").is_err());
    }

    #[test]
    fn prompt_model_and_instructions_reach_every_named_provider() {
        for (provider, program) in [
            ("claude_code", "claude"),
            ("codex_cli", "codex"),
            ("cursor_cli", "cursor-agent"),
            ("gemini_cli", "gemini"),
            ("kiro", "kiro-cli"),
            ("opencode", "opencode"),
        ] {
            for ceiling in CEILINGS {
                let line = line(provider, program, ceiling);
                for part in ["do it", "--model some-model", "be brief"] {
                    assert!(line.contains(part), "{provider}: {line}");
                }
            }
        }
    }

    #[test]
    fn only_workspace_write_may_change_files() {
        for (provider, program, grant) in [
            ("claude_code", "claude", "--permission-mode acceptEdits"),
            ("codex_cli", "codex", "--sandbox workspace-write"),
            ("cursor_cli", "cursor-agent", "--force"),
            ("gemini_cli", "gemini", "--approval-mode auto_edit"),
            ("kiro", "kiro-cli", "write"),
            ("opencode", "opencode", "--agent build"),
        ] {
            for ceiling in CEILINGS {
                let line = line(provider, program, ceiling);
                let granted = ceiling == PermissionCeiling::WorkspaceWrite;
                assert_eq!(line.contains(grant), granted, "{provider} {ceiling:?}: {line}");
            }
        }
    }

    #[test]
    fn claude_runs_commands_only_inside_the_sandbox() {
        for ceiling in CEILINGS {
            let line = line("claude_code", "claude", ceiling);
            let sandboxed = line.contains(r#""allowUnsandboxedCommands":false"#);
            assert_eq!(sandboxed, ceiling == PermissionCeiling::WorkspaceWrite, "{line}");
        }
    }

    #[test]
    fn nothing_ever_bypasses_the_provider_permissions() {
        for provider in ["claude_code", "codex_cli", "cursor_cli", "gemini_cli", "kiro", "opencode"]
        {
            for ceiling in CEILINGS {
                let line = line(provider, "cli", ceiling);
                for bypass in ["dangerously", "bypass", "yolo", "danger-full-access", "trust-all"] {
                    assert!(!line.contains(bypass), "{provider}: {line}");
                }
            }
        }
    }

    #[test]
    fn the_cursor_app_binary_goes_through_its_agent_subcommand() {
        assert!(
            line("cursor_cli", "/usr/bin/cursor", PermissionCeiling::ReadOnly)
                .starts_with("agent -p")
        );
        assert!(line("cursor_cli", "cursor-agent", PermissionCeiling::ReadOnly).starts_with("-p"));
    }
}
