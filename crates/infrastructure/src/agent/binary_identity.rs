//! Validates CLI `--version` / identity output per provider slug.

use domain::AgentKindSlug;

/// Whether version/help output matches the expected provider.
#[must_use]
pub fn version_output_matches(slug: &AgentKindSlug, version_line: &str, binary_name: &str) -> bool {
    let lower = version_line.to_ascii_lowercase();
    match slug.as_str() {
        "claude_code" => lower.contains("claude") && !lower.contains("anthropic desktop"),
        "codex_cli" => lower.contains("codex") || lower.contains("openai"),
        "cursor_cli" => cursor_agent_identity(version_line, &lower, binary_name),
        "opencode" => lower.contains("opencode") || only_a_number(version_line),
        "gemini_cli" => lower.contains("gemini") || only_a_number(version_line),
        "kiro" => lower.contains("kiro"),
        "generic" => lower.contains("generic"),
        _ => true,
    }
}

/// Some CLIs answer `1.19.6` alone. The name of the program is what tells them apart.
fn only_a_number(version_line: &str) -> bool {
    let line = version_line.trim();
    let line = line.strip_prefix('v').unwrap_or(line);
    let mut parts = line.split('.');
    let number = |part: Option<&str>| {
        part.is_some_and(|own| !own.is_empty() && own.chars().all(|one| one.is_ascii_digit()))
    };
    !line.contains(char::is_whitespace) && number(parts.next()) && number(parts.next())
}

fn cursor_agent_identity(version_line: &str, lower: &str, _binary_name: &str) -> bool {
    let line = version_line.trim();
    if lower.contains("visual studio code") || lower.contains("vscode") {
        return false;
    }
    if lower.contains("grok") {
        return false;
    }
    if is_cursor_agent_dated_build(line) {
        return true;
    }
    if lower.contains("cursor") || lower.contains("cursor-agent") {
        return true;
    }
    if is_bare_semver_version(line) {
        return false;
    }
    false
}

fn is_cursor_agent_dated_build(line: &str) -> bool {
    let Some((date, commit)) = line.split_once('-') else {
        return false;
    };
    if commit.is_empty() || !commit.chars().all(|ch| ch.is_ascii_hexdigit()) {
        return false;
    }
    let mut segments = date.split('.');
    let Some(year) = segments.next() else {
        return false;
    };
    let Some(month) = segments.next() else {
        return false;
    };
    let Some(day) = segments.next() else {
        return false;
    };
    if segments.next().is_some() {
        return false;
    }
    year.len() == 4
        && month.len() == 2
        && day.len() == 2
        && year.chars().all(|c| c.is_ascii_digit())
        && month.chars().all(|c| c.is_ascii_digit())
        && day.chars().all(|c| c.is_ascii_digit())
}

#[allow(clippy::redundant_closure_for_method_calls)]
fn is_bare_semver_version(line: &str) -> bool {
    let mut segments = line.split('.');
    let Some(major) = segments.next() else {
        return false;
    };
    let Some(minor) = segments.next() else {
        return false;
    };
    let patch = segments.next();
    if major.is_empty() || minor.is_empty() {
        return false;
    }
    if !major.chars().all(|c| c.is_ascii_digit()) || !minor.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let Some(patch) = patch else {
        return segments.next().is_none();
    };
    let patch_digits: String = patch.chars().take_while(|ch| ch.is_ascii_digit()).collect();
    if patch_digits.is_empty() {
        return false;
    }
    let patch_rest: String = patch.chars().skip(patch_digits.len()).collect();
    segments.next().is_none() && patch_rest.is_empty()
}

#[cfg(test)]
mod tests {
    use super::version_output_matches;
    use domain::AgentKindSlug;

    fn cursor_slug() -> AgentKindSlug {
        AgentKindSlug::new("cursor_cli").expect("slug")
    }

    #[test]
    fn a_version_alone_is_enough_for_the_clis_that_say_nothing_else() {
        for (slug, line) in [("opencode", "1.19.6"), ("gemini_cli", "0.75.0-nightly.1")] {
            let slug = AgentKindSlug::new(slug).expect("slug");
            assert!(version_output_matches(&slug, line, "cli"), "{line}");
            assert!(!version_output_matches(&slug, "Usage: other tool 1.2", "cli"));
        }
    }

    #[test]
    fn accepts_cursor_agent_dated_build() {
        let slug = cursor_slug();
        assert!(version_output_matches(&slug, "2026.12.15-99da7c2", "cursor-agent"));
    }

    #[test]
    fn accepts_cursor_agent_named_version() {
        let slug = cursor_slug();
        assert!(version_output_matches(&slug, "cursor-agent 2.0.1", "cursor-agent"));
    }

    #[test]
    fn rejects_grok_versions() {
        let slug = cursor_slug();
        assert!(!version_output_matches(&slug, "2.0.25", "agent"));
        assert!(!version_output_matches(&slug, "grok 2.0.25", "agent"));
        assert!(!version_output_matches(&slug, "Grok Agent 1.0", "cursor-agent"));
    }

    #[test]
    fn rejects_cursor_editor_semver_launcher() {
        let slug = cursor_slug();
        assert!(!version_output_matches(&slug, "3.35.11", "cursor-agent"));
    }

    #[test]
    fn accepts_dated_build_for_agent_alias() {
        let slug = cursor_slug();
        assert!(version_output_matches(&slug, "2025.09.12-4852336", "agent"));
    }
}
