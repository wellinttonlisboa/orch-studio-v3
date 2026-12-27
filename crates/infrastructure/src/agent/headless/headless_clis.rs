//! [`HeadlessClis`].

use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use domain::AgentTask;

use super::claude_code::ClaudeCodeHeadless;
use super::codex_cli::CodexCliHeadless;
use super::cursor_cli::CursorCliHeadless;
use super::gemini_cli::GeminiCliHeadless;
use super::generic::GenericHeadless;
use super::kiro::KiroHeadless;
use super::open_code::OpenCodeHeadless;
use super::{Conversation, HeadlessCli, HeadlessInvocation, RunFiles};
use crate::agent::dialogue::Monologue;
use crate::agent::output::{AgentOutputReader, ToolNames};
use crate::agent::search_path::SearchPathResolver;

/// Code of a run refused because the provider has no headless mode here.
const NO_HEADLESS_MODE: &str = "agent.no_headless_mode";

/// Headless support of every built-in provider.
pub struct HeadlessClis {
    clis: Vec<Box<dyn HeadlessCli>>,
    run_files_root: PathBuf,
}

impl HeadlessClis {
    /// Run files go under `run_files_root`, a folder of the application.
    pub fn builtin(run_files_root: PathBuf) -> Self {
        Self {
            run_files_root,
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

    /// Prepares `task` for `program`, configuration files included, when nobody can answer.
    pub async fn invocation(
        &self,
        program: &Path,
        task: &AgentTask,
    ) -> Result<HeadlessInvocation, PortError> {
        let mut files = RunFiles::create(&self.run_files_root)?;
        let invocation = self.find(&task.provider_slug)?.invocation(program, task, &mut files)?;
        Ok(on_search_path(invocation.owning(files)).await)
    }

    /// Prepares `task` for `program` when a person may answer. A CLI that cannot wait only tells
    /// what it does.
    pub async fn conversation(
        &self,
        program: &Path,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<Conversation, PortError> {
        let mut files = RunFiles::create(&self.run_files_root)?;
        let cli = self.find(&task.provider_slug)?;
        let (invocation, dialogue): Conversation =
            match cli.conversation(task, folder, tool_names(task, folder), &mut files)? {
                Some(own) => own,
                None => (
                    cli.invocation(program, task, &mut files)?,
                    Box::new(Monologue(cli.reader(tool_names(task, folder)))),
                ),
            };
        Ok((on_search_path(invocation.owning(files)).await, dialogue))
    }

    /// Understands what the CLI of `task` writes when it works in `folder`.
    pub fn reader(
        &self,
        task: &AgentTask,
        folder: &Path,
    ) -> Result<Box<dyn AgentOutputReader>, PortError> {
        Ok(self.find(&task.provider_slug)?.reader(tool_names(task, folder)))
    }

    /// Fails for an unknown provider rather than guess a command line.
    pub fn find(&self, provider_slug: &str) -> Result<&dyn HeadlessCli, PortError> {
        self.clis
            .iter()
            .find(|cli| cli.provider_slug() == provider_slug)
            .map(AsRef::as_ref)
            .ok_or_else(|| PortError::Refused {
                code: NO_HEADLESS_MODE,
                subject: provider_slug.to_owned(),
            })
    }
}

/// An app opened from the desktop gets a short PATH; the CLI and the MCP servers it starts need the
/// one that found the CLI.
async fn on_search_path(mut invocation: HeadlessInvocation) -> HeadlessInvocation {
    let directories = SearchPathResolver::new().search_directories().await;
    if let Ok(path) = std::env::join_paths(directories.iter()) {
        invocation.env.push(("PATH".to_owned(), path.to_string_lossy().into_owned()));
    }
    invocation
}

fn tool_names(task: &AgentTask, folder: &Path) -> ToolNames {
    let servers = task.mcp_servers.iter().map(|server| server.id.as_str().to_owned()).collect();
    ToolNames::new(folder, servers)
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;

    use application::agent::ports::AgentRegistry;
    use domain::{
        AgentExecutionSettings, AgentKindSlug, AgentProfile, AgentProfileId, AgentProfileParams,
        AgentProfileSlug, AgentTask, CardStage, ConnectedMcpServer, McpServerId, McpTransport,
        ModelEntry, ModelId, PermissionCeiling, ProviderModelCatalog, ReasoningEffort,
    };

    use tempfile::TempDir;

    use super::{HeadlessClis, HeadlessInvocation, RunFiles};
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
            stage_bindings: vec![CardStage::Implement],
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
            mcp_servers: vec![],
        }
    }

    fn prepared(provider: &str, program: &str, task: &AgentTask) -> (HeadlessInvocation, TempDir) {
        let root = TempDir::new().expect("root");
        let mut files = RunFiles::create(&root.path().join("runs")).expect("files");
        let invocation = HeadlessClis::builtin(PathBuf::new())
            .find(provider)
            .expect("provider")
            .invocation(Path::new(program), task, &mut files)
            .expect("invocation")
            .owning(files);
        (invocation, root)
    }

    fn line(provider: &str, program: &str, ceiling: PermissionCeiling) -> String {
        let (invocation, _root) = prepared(provider, program, &task(provider, ceiling));
        let stdin = invocation.stdin.map(|text| format!(" < {text}")).unwrap_or_default();
        format!("{}{stdin}", invocation.args.join(" "))
    }

    fn with_mcp(provider: &str) -> AgentTask {
        let server = |id: &str, transport| ConnectedMcpServer {
            id: McpServerId::new(id).expect("id"),
            transport,
            allowed_tools: vec![format!("get_{id}")],
            refused_tools: vec![],
        };
        AgentTask {
            mcp_servers: vec![
                server(
                    "docs",
                    McpTransport::Stdio {
                        command: "npx".to_owned(),
                        args: vec!["-y".to_owned(), "docs \"mcp\"".to_owned()],
                        env: vec!["DOCS_TOKEN=s3cret=1".to_owned()],
                    },
                ),
                server(
                    "jira",
                    McpTransport::Http {
                        url: "https://jira.example/mcp".to_owned(),
                        headers: vec!["Authorization: Bearer s3cret".to_owned()],
                    },
                ),
            ],
            ..task(provider, PermissionCeiling::ReadOnly)
        }
    }

    /// Everything the CLI can read: arguments, environment and the files of the run.
    fn visible_configuration(invocation: &HeadlessInvocation, root: &Path) -> String {
        let mut text = invocation.args.join("\n");
        for (key, value) in &invocation.env {
            text.extend(["\n", key.as_str(), "=", value.as_str()]);
        }
        let mut folders = vec![root.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).expect("folder").flatten() {
                if entry.path().is_dir() {
                    folders.push(entry.path());
                } else {
                    text.push_str(&std::fs::read_to_string(entry.path()).expect("file"));
                }
            }
        }
        text
    }

    #[test]
    fn mcp_servers_reach_the_agent_and_credentials_stay_out_of_the_arguments() {
        for (provider, allows_tools) in [
            ("claude_code", "mcp__docs__get_docs,mcp__jira__get_jira"),
            ("codex_cli", "mcp_servers.jira.enabled_tools=[\"get_jira\"]"),
            ("cursor_cli", "--approve-mcps"),
            ("gemini_cli", "\"get_jira\""),
            ("opencode", r#""jira_*":"deny","jira_get_jira":"allow""#),
        ] {
            let (invocation, root) = prepared(provider, "cli", &with_mcp(provider));
            let args = invocation.args.join("\n");
            assert!(!args.contains("s3cret"), "{provider}: {args}");
            let text = visible_configuration(&invocation, root.path());
            for part in [
                "npx",
                "docs \\\"mcp\\\"",
                "s3cret=1",
                "https://jira.example/mcp",
                "Bearer s3cret",
                allows_tools,
            ] {
                assert!(text.contains(part), "{provider} lacks {part}: {text}");
            }
        }
    }

    #[test]
    fn a_refused_tool_is_refused_or_its_server_stays_out() {
        for (provider, refusal) in [
            ("claude_code", "Bash,mcp__docs__create_doc"),
            ("codex_cli", "mcp_servers.docs.enabled_tools=[\"get_docs\"]"),
            ("gemini_cli", "\"get_docs\""),
            ("opencode", r#""docs_*":"deny""#),
        ] {
            let mut task = with_mcp(provider);
            task.mcp_servers[0].refused_tools = vec!["create_doc".to_owned()];
            let (invocation, root) = prepared(provider, "cli", &task);
            let text = visible_configuration(&invocation, root.path());
            assert!(text.contains(refusal), "{provider}: {text}");
        }
        let mut task = with_mcp("cursor_cli");
        task.mcp_servers[0].refused_tools = vec!["create_doc".to_owned()];
        let (invocation, root) = prepared("cursor_cli", "cli", &task);
        let text = visible_configuration(&invocation, root.path());
        assert!(!text.contains("npx") && text.contains("https://jira.example/mcp"), "{text}");
    }

    #[test]
    fn run_files_are_private_and_go_away_with_the_run() {
        let (invocation, root) = prepared("claude_code", "claude", &with_mcp("claude_code"));
        let runs = root.path().join("runs");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&runs).expect("runs").permissions().mode();
            assert_eq!(mode & 0o077, 0);
        }
        assert_eq!(std::fs::read_dir(&runs).expect("runs").count(), 1);
        drop(invocation);
        assert_eq!(std::fs::read_dir(&runs).expect("runs").count(), 0);
    }

    #[test]
    fn every_registered_provider_has_a_headless_cli() {
        let registry = BuiltinAgentRegistry::new(Arc::new(DetectionServices {
            search_path: Arc::new(SearchPathResolver::new()),
            capability_cache: Arc::new(CapabilityProbeCache::with_config_dir(PathBuf::from("."))),
            clock: Arc::new(SystemClock),
        }));
        let clis = HeadlessClis::builtin(PathBuf::new());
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
    fn every_cli_with_a_format_for_programs_is_asked_for_it() {
        for (provider, format) in [
            ("claude_code", "--output-format stream-json --verbose"),
            ("codex_cli", "exec --json"),
            ("cursor_cli", "--output-format stream-json"),
            ("gemini_cli", "--output-format stream-json"),
            ("opencode", "run --format json"),
        ] {
            let line = line(provider, "cli", PermissionCeiling::ReadOnly);
            assert!(line.contains(format), "{provider}: {line}");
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

    /// The command line and everything said first, for a run where a person may answer.
    fn conversation(provider: &str, task: &AgentTask) -> Option<(HeadlessInvocation, String)> {
        let root = TempDir::new().expect("root");
        let mut files = RunFiles::create(&root.path().join("runs")).expect("files");
        let folder = Path::new("/work");
        let clis = HeadlessClis::builtin(PathBuf::new());
        let own = clis
            .find(provider)
            .expect("provider")
            .conversation(task, folder, super::tool_names(task, folder), &mut files)
            .expect("conversation");
        own.map(|(invocation, mut dialogue)| {
            assert!(dialogue.takes_answers() && invocation.stdin.is_none());
            let mut said = dialogue.open();
            // What Codex hears before it gets the prompt.
            for id in 1..=2 {
                let line = format!(r#"{{"id":{id},"result":{{"thread":{{"id":"t"}}}}}}"#);
                said.extend(dialogue.hear(&line, &line).say);
            }
            let text = format!("{}\n{}", invocation.args.join(" "), said.join("\n"));
            (invocation, text)
        })
    }

    #[test]
    fn a_cli_that_waits_gets_the_whole_task_and_asks_beyond_its_ceiling() {
        for (provider, parts) in [
            (
                "claude_code",
                [
                    "--disallowedTools Edit,Write,NotebookEdit,Bash",
                    "--permission-mode acceptEdits --settings {\"sandbox\":{\"enabled\":true",
                    "--permission-mode default",
                ],
            ),
            (
                "codex_cli",
                [
                    r#""approvalPolicy":"never""#,
                    r#""sandbox":"workspace-write""#,
                    r#""approvalPolicy":"untrusted""#,
                ],
            ),
        ] {
            for (ceiling, part) in CEILINGS.into_iter().zip(parts) {
                let (_, text) = conversation(provider, &task(provider, ceiling)).expect("waits");
                for wanted in [part, "do it", "some-model", "be brief", "high"] {
                    assert!(text.contains(wanted), "{provider} {ceiling:?} lacks {wanted}: {text}");
                }
                for bypass in ["dangerously", "bypass", "danger-full-access"] {
                    assert!(!text.contains(bypass), "{provider}: {text}");
                }
            }
            let (invocation, text) = conversation(provider, &with_mcp(provider)).expect("waits");
            let args = invocation.args.join(" ");
            assert!(!args.contains("s3cret") && text.contains("jira"), "{provider}: {text}");
        }
        for provider in ["cursor_cli", "gemini_cli", "opencode", "kiro"] {
            let task = task(provider, PermissionCeiling::WorkspaceWrite);
            assert!(conversation(provider, &task).is_none(), "{provider}");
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
