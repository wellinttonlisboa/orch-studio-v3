//! [`PluginsOff`].

use std::collections::BTreeSet;

/// Plugins of Claude Code that a project turns off, as `plugin@marketplace`. The skills that they
/// bring to the computer do not count in that project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PluginsOff(pub BTreeSet<String>);
