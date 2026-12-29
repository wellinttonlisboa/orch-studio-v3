//! Claude Code: `claude -p`. Permissions and questions come through it too.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{AgentMemory, AgentTask, McpTransport, PermissionCeiling, ResumedSession, SessionAsk};
use serde_json::json;

use super::claude_sessions::is_kept;
use super::headless_invocation::{args, push_model};
use super::mcp_entry::plain_name;
use super::skill_files::SkillFiles;
use super::{Conversation, HeadlessCli, HeadlessInvocation, RunFiles, Workplace, mcp_entry};
use crate::agent::dialogue::{ClaudeCodeDialogue, SeenImage, cost_usd};

/// Shell commands run without asking, but only inside the operating system sandbox: they write to
/// the project alone and have no direct network. Where the sandbox is missing they stay refused.
const SANDBOXED_COMMANDS: &str = r#"{"sandbox":{"enabled":true,"autoAllowBashIfSandboxed":true,"allowUnsandboxedCommands":false}}"#;

/// Command of the CLI.
const SUM_UP: &str = "/compact";

pub(super) struct ClaudeCodeHeadless;

impl HeadlessCli for ClaudeCodeHeadless {
    fn provider_slug(&self) -> &'static str {
        "claude_code"
    }

    fn conversation(&self, task: &AgentTask, at: Workplace<'_>) -> Result<Conversation, PortError> {
        let mut args = args(&["-p", "--output-format", "stream-json", "--verbose"]);
        args.extend(self::args(&["--input-format", "stream-json"]));
        args.extend(self::args(&["--permission-prompt-tool", "stdio"]));
        push_settings(&mut args, task, at.files)?;
        let ceiling = task.settings.permission_ceiling();
        let mut hears = (task.prompt.clone(), 0.0);
        if let AgentMemory::GoOn(session) = &task.memory {
            if is_kept(&session.id) {
                hears = (words(session), cost_usd(session));
                args.extend(["--resume".to_owned(), session.id.clone()]);
            } else if session.ask == SessionAsk::SumUp {
                return Err(PortError::missing("session.nothing_to_sum_up", ""));
            }
        }
        let images = SeenImage::of(task)?;
        let dialogue = ClaudeCodeDialogue::new(at.tools, hears.0, images, ceiling, hears.1);
        Ok((HeadlessInvocation::talking(args), Box::new(dialogue)))
    }
}

fn words(session: &ResumedSession) -> String {
    match &session.ask {
        SessionAsk::Say(news) => news.clone(),
        SessionAsk::SumUp => SUM_UP.to_owned(),
    }
}

/// What the task asks for.
fn push_settings(
    args: &mut Vec<String>,
    task: &AgentTask,
    files: &RunFiles,
) -> Result<(), PortError> {
    let mut refused: Vec<String> = Vec::new();
    let skills = SkillFiles::write(task, files)?;
    // `default` asks for whatever the user's own rules do not already allow.
    match task.settings.permission_ceiling() {
        // Read-only also overrides those rules.
        PermissionCeiling::ReadOnly => {
            refused.extend(["Edit", "Write", "NotebookEdit", "Bash"].map(str::to_owned));
            args.extend(self::args(&["--permission-mode", "default"]));
        }
        PermissionCeiling::WorkspaceWrite => args.extend(self::args(&[
            "--permission-mode",
            "acceptEdits",
            "--settings",
            SANDBOXED_COMMANDS,
        ])),
        PermissionCeiling::ApprovalRequired => {
            args.extend(self::args(&["--permission-mode", "default"]));
        }
    }
    push_model(args, task);
    let mut allowed = Vec::new();
    if !task.mcp_servers.is_empty() {
        let servers = mcp_entry::entries(&task.mcp_servers, |transport| {
            let mut entry = mcp_entry::common(transport);
            entry["type"] = match transport {
                McpTransport::Stdio { .. } => json!("stdio"),
                McpTransport::Http { .. } => json!("http"),
            };
            entry
        });
        let config = files.write_json("mcp.json", &json!({ "mcpServers": servers }))?;
        for server in &task.mcp_servers {
            let name = |tool: &String| format!("mcp__{}__{}", server.id.as_str(), plain_name(tool));
            allowed.extend(server.allowed_tools.iter().map(name));
            refused.extend(server.refused_tools.iter().map(name));
        }
        args.extend(["--mcp-config".to_owned(), config.display().to_string()]);
    }
    if let Some(folder) = &skills.folder {
        allowed.push(may_read(folder));
    }
    if !allowed.is_empty() {
        args.extend(["--allowedTools".to_owned(), allowed.join(",")]);
    }
    if !refused.is_empty() {
        args.extend(["--disallowedTools".to_owned(), refused.join(",")]);
    }
    if let Some(effort) = task.settings.reasoning_effort() {
        args.extend(["--effort".to_owned(), effort.as_str().to_owned()]);
    }
    if let Some(instructions) = skills.instructions {
        args.extend(["--append-system-prompt".to_owned(), instructions]);
    }
    Ok(())
}

/// Rule that lets the agent read a folder outside the project without asking. The CLI wants an
/// absolute path after two slashes, and a drive of Windows as a folder (`//c/Users`).
fn may_read(folder: &Path) -> String {
    let folder = folder.display().to_string().replace('\\', "/");
    let folder = match folder.split_once(":/") {
        Some((drive, rest)) => format!("{}/{rest}", drive.to_lowercase()),
        None => folder.trim_start_matches('/').to_owned(),
    };
    format!("Read(//{folder}/**)")
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::may_read;

    #[test]
    fn a_folder_is_told_as_the_cli_wants_it() {
        assert_eq!(may_read(Path::new("/a b/skills")), "Read(//a b/skills/**)");
        assert_eq!(may_read(Path::new(r"C:\runs\skills")), "Read(//c/runs/skills/**)");
    }
}
