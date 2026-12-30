//! [`EffectiveSet`].

use super::effective_item::EffectiveItem;

/// Effective items of every kind, in tab order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveSet {
    /// Skills.
    pub skills: Vec<EffectiveItem>,
    /// Rules.
    pub rules: Vec<EffectiveItem>,
    /// Hooks.
    pub hooks: Vec<EffectiveItem>,
    /// Workflows.
    pub workflows: Vec<EffectiveItem>,
    /// Profiles.
    pub profiles: Vec<EffectiveItem>,
}
