//! [`SkillOrigin`].

/// Whose folder a skill is in. Only the ones of this app are written by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SkillOrigin {
    /// `.code/skills`, or the configuration folder of the app.
    #[default]
    CodeStudio,
    /// `.claude/skills`.
    ClaudeCode,
    /// `.agents/skills`, which many tools share.
    Agents,
    /// `.codex/skills`.
    Codex,
}
