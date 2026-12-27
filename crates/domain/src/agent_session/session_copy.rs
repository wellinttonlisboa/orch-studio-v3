//! [`SessionCopy`].

use super::agent_session_id::AgentSessionId;

/// Letters of the title in a branch name.
const TITLE_LETTERS: usize = 40;

/// A copy of the project where only one conversation works: a worktree with a branch of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCopy {
    /// Where the agent works, relative to the project.
    pub folder: String,
    /// Its branch.
    pub branch: String,
    /// The commit that it began from.
    pub base_sha: String,
}

impl SessionCopy {
    /// Name of the branch of a conversation. The end of the id tells two equal titles apart.
    #[must_use]
    pub fn branch_name(title: &str, id: &AgentSessionId) -> String {
        let mut words = String::new();
        for ch in title.chars().take(TITLE_LETTERS) {
            if ch.is_ascii_alphanumeric() {
                words.push(ch.to_ascii_lowercase());
            } else if !words.is_empty() && !words.ends_with('-') {
                words.push('-');
            }
        }
        let id: String = id.as_str().chars().filter(char::is_ascii_alphanumeric).collect();
        let end = &id[id.len().saturating_sub(6)..];
        format!("chat/{}-{end}", words.trim_end_matches('-')).replace("/-", "/")
    }
}

#[cfg(test)]
mod tests {
    use super::{AgentSessionId, SessionCopy};

    #[test]
    fn a_branch_is_named_after_the_conversation() {
        let id = AgentSessionId::new("session-1700000123456").expect("id");
        let name = |title: &str| SessionCopy::branch_name(title, &id);
        assert_eq!(name("Trocar datas: já!"), "chat/trocar-datas-j-123456");
        assert_eq!(name("--flag"), "chat/flag-123456");
        assert_eq!(name("日本"), "chat/123456");
    }
}
