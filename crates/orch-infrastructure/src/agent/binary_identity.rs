//! Validates CLI `--version` / identity output per provider slug.

use orch_domain::AgentKindSlug;

/// Whether version/help output matches the expected provider.
#[must_use]
pub fn version_output_matches(slug: &AgentKindSlug, version_line: &str, binary_name: &str) -> bool {
    let lower = version_line.to_ascii_lowercase();
    match slug.as_str() {
        "claude_code" => lower.contains("claude") && !lower.contains("anthropic desktop"),
        "codex_cli" => lower.contains("codex") || lower.contains("openai"),
        "cursor_cli" => cursor_agent_identity(&lower, binary_name),
        "opencode" => lower.contains("opencode") || lower.contains("open code"),
        "gemini_cli" => lower.contains("gemini"),
        "kiro" => lower.contains("kiro"),
        "generic" => lower.contains("orch") || lower.contains("generic"),
        _ => true,
    }
}

fn cursor_agent_identity(lower: &str, binary_name: &str) -> bool {
    if lower.contains("visual studio code") || lower.contains("vscode") {
        return false;
    }
    if lower.contains("grok") && !lower.contains("cursor") {
        return false;
    }
    if binary_name == "agent" {
        return lower.contains("cursor") || lower.contains("cursor-agent");
    }
    lower.contains("cursor")
}

#[cfg(test)]
mod tests {
    use super::version_output_matches;
    use orch_domain::AgentKindSlug;

    #[test]
    fn cursor_agent_rejects_grok_decoy() {
        let slug = AgentKindSlug::new("cursor_cli").expect("slug");
        assert!(!version_output_matches(&slug, "Grok Agent 1.0", "cursor-agent"));
    }

    #[test]
    fn cursor_agent_accepts_cursor_version() {
        let slug = AgentKindSlug::new("cursor_cli").expect("slug");
        assert!(version_output_matches(&slug, "cursor-agent 2.0.1", "cursor-agent"));
    }
}
