//! [`McpToolAccess`].

/// Verbs that start the name of a tool that only reads.
const READ_VERBS: &[&str] = &[
    "ask", "browse", "check", "compare", "count", "describe", "diff", "explain", "fetch", "find",
    "get", "info", "inspect", "list", "lookup", "query", "read", "resolve", "retrieve", "search",
    "show", "status", "view", "whoami",
];

/// What a tool hands back when its name ends like this, whatever the first word is.
const READ_NOUNS: &[&str] = &[
    "docs",
    "documentation",
    "examples",
    "guide",
    "guides",
    "help",
    "info",
    "instructions",
    "readme",
    "schema",
];

/// Verbs that change something even when the name ends in a noun above.
const WRITE_VERBS: &[&str] = &[
    "add", "archive", "close", "create", "delete", "deploy", "drop", "execute", "insert", "merge",
    "patch", "post", "publish", "push", "put", "remove", "run", "send", "set", "update", "write",
];

/// Whether a tool only reads or may change something.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum McpToolAccess {
    /// Reads.
    Read,
    /// May change something.
    Write,
}

impl McpToolAccess {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
        }
    }

    /// Parses a stable API token; anything unknown counts as writing.
    #[must_use]
    pub fn from_token(raw: &str) -> Self {
        if raw == "read" { Self::Read } else { Self::Write }
    }

    /// The server's own hints win, then the words of the name. A tool that cannot be told apart
    /// counts as writing, the side a person has to turn on.
    #[must_use]
    pub fn classify(name: &str, read_only: Option<bool>, destructive: Option<bool>) -> Self {
        if read_only == Some(true) {
            return Self::Read;
        }
        if read_only == Some(false) || destructive == Some(true) {
            return Self::Write;
        }
        let words = words(name);
        let first = words.first().map_or("", String::as_str);
        let last = words.last().map_or("", String::as_str);
        let reads = READ_VERBS.contains(&first)
            || (READ_NOUNS.contains(&last) && !WRITE_VERBS.contains(&first));
        if reads { Self::Read } else { Self::Write }
    }
}

/// Lower-case words of a `snake_case`, `kebab-case`, `dotted.name` or `camelCase` name.
fn words(name: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut after_lower = false;
    for ch in name.chars() {
        let boundary = !ch.is_ascii_alphanumeric() || (after_lower && ch.is_ascii_uppercase());
        if boundary {
            words.push(String::new());
        }
        if ch.is_ascii_alphanumeric()
            && let Some(word) = words.last_mut()
        {
            word.push(ch.to_ascii_lowercase());
        }
        after_lower = ch.is_ascii_lowercase();
    }
    words.retain(|word| !word.is_empty());
    words
}

#[cfg(test)]
mod tests {
    use super::McpToolAccess::{self, Read, Write};

    #[test]
    fn hints_win_over_names() {
        assert_eq!(McpToolAccess::classify("delete_issue", Some(true), None), Read);
        assert_eq!(McpToolAccess::classify("get_issue", Some(false), None), Write);
        assert_eq!(McpToolAccess::classify("get_issue", None, Some(true)), Write);
    }

    #[test]
    fn names_decide_without_hints() {
        for name in ["get_issue", "searchIssues", "list-projects", "jira.guide", "whoami"] {
            assert_eq!(McpToolAccess::classify(name, None, None), Read, "{name}");
        }
        for name in ["create_issue", "updateIssue", "jira", "", "write_docs", "transition"] {
            assert_eq!(McpToolAccess::classify(name, None, None), Write, "{name}");
        }
    }
}
