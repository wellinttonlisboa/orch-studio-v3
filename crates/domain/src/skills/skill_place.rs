//! [`SkillPlace`].

/// Where a skill is on this computer, for an agent that reads it there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillPlace {
    /// Its own folder, whole and without links.
    pub folder: String,
    /// Whether there is more than its `SKILL.md`, as scripts and references.
    pub has_more: bool,
}
