//! Maps provider slugs to non-interactive CLI argument vectors.

use std::path::Path;

/// Resolved argv for spawning a provider CLI.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliProviderArgv {
    /// Arguments after the program path (prompt may be passed via stdin instead).
    pub args: Vec<String>,
    /// When set, the prompt is written to stdin and must not appear in `args`.
    pub stdin_prompt: Option<String>,
}

/// Builds argv for a non-interactive agent invocation.
pub fn build_cli_provider_argv(
    provider_slug: &str,
    program: &str,
    prompt: &str,
    model: Option<&str>,
) -> CliProviderArgv {
    let base = Path::new(program).file_name().and_then(|name| name.to_str()).unwrap_or(program);
    let lower_base = base.to_ascii_lowercase();
    match provider_slug {
        "claude_code" => CliProviderArgv { args: claude_args(prompt, model), stdin_prompt: None },
        "cursor_cli" => build_cursor_argv(&lower_base, program, prompt, model),
        "codex_cli" => {
            CliProviderArgv { args: vec!["exec".to_owned(), prompt.to_owned()], stdin_prompt: None }
        }
        "gemini_cli" => CliProviderArgv { args: gemini_args(prompt, model), stdin_prompt: None },
        "open_code" => {
            CliProviderArgv { args: vec!["run".to_owned(), prompt.to_owned()], stdin_prompt: None }
        }
        "kiro" => CliProviderArgv {
            args: vec!["chat".to_owned(), "--no-interactive".to_owned(), prompt.to_owned()],
            stdin_prompt: None,
        },
        _ => CliProviderArgv { args: Vec::new(), stdin_prompt: Some(prompt.to_owned()) },
    }
}

fn claude_args(prompt: &str, model: Option<&str>) -> Vec<String> {
    let mut args =
        vec!["-p".to_owned(), prompt.to_owned(), "--output-format".to_owned(), "json".to_owned()];
    push_model_flag(&mut args, model);
    args
}

fn gemini_args(prompt: &str, model: Option<&str>) -> Vec<String> {
    let mut args = vec!["-p".to_owned(), prompt.to_owned()];
    push_model_flag(&mut args, model);
    args
}

fn push_model_flag(args: &mut Vec<String>, model: Option<&str>) {
    if let Some(model) = model.filter(|value| !value.trim().is_empty()) {
        args.push("--model".to_owned());
        args.push(model.to_owned());
    }
}

fn build_cursor_argv(
    lower_base: &str,
    program: &str,
    prompt: &str,
    model: Option<&str>,
) -> CliProviderArgv {
    let args = if lower_base == "cursor" {
        cursor_app_agent_args(prompt, model)
    } else {
        let _ = program;
        cursor_headless_args(prompt, model)
    };
    CliProviderArgv { args, stdin_prompt: None }
}

fn cursor_headless_args(prompt: &str, model: Option<&str>) -> Vec<String> {
    let mut args =
        vec!["-p".to_owned(), prompt.to_owned(), "--output-format".to_owned(), "json".to_owned()];
    push_model_flag(&mut args, model);
    args
}

fn cursor_app_agent_args(prompt: &str, model: Option<&str>) -> Vec<String> {
    let mut args = vec![
        "agent".to_owned(),
        "-p".to_owned(),
        prompt.to_owned(),
        "--output-format".to_owned(),
        "json".to_owned(),
    ];
    push_model_flag(&mut args, model);
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_argv_includes_json_output() {
        let plan = build_cli_provider_argv("claude_code", "/usr/bin/claude", "hi", Some("sonnet"));
        assert_eq!(plan.args[0], "-p");
        assert!(plan.args.contains(&"json".to_owned()));
        assert!(plan.args.contains(&"--model".to_owned()));
    }

    #[test]
    fn cursor_gui_binary_uses_agent_subcommand() {
        let plan = build_cli_provider_argv("cursor_cli", "/usr/local/bin/cursor", "hi", None);
        assert_eq!(plan.args[0], "agent");
        assert!(plan.args.contains(&"-p".to_owned()));
    }

    #[test]
    fn cursor_agent_binary_uses_headless_flags() {
        let plan = build_cli_provider_argv("cursor_cli", "/usr/bin/cursor-agent", "hi", None);
        assert_eq!(plan.args[0], "-p");
        assert!(!plan.args.contains(&"agent".to_owned()));
    }

    #[test]
    fn codex_uses_exec_subcommand() {
        let plan = build_cli_provider_argv("codex_cli", "codex", "run task", None);
        assert_eq!(plan.args, vec!["exec".to_owned(), "run task".to_owned()]);
    }

    #[test]
    fn gemini_uses_dash_p() {
        let plan = build_cli_provider_argv("gemini_cli", "gemini", "x", None);
        assert_eq!(plan.args[0], "-p");
    }

    #[test]
    fn opencode_uses_run() {
        let plan = build_cli_provider_argv("open_code", "opencode", "x", None);
        assert_eq!(plan.args[0], "run");
    }

    #[test]
    fn kiro_uses_non_interactive_chat() {
        let plan = build_cli_provider_argv("kiro", "kiro-cli", "x", None);
        assert!(plan.args.contains(&"--no-interactive".to_owned()));
    }
}
