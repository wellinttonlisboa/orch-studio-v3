//! [`CheckCategory`] groupings for doctor checks.

/// Logical grouping for a doctor check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CheckCategory {
    /// Host toolchain (git, shells).
    Toolchain,
    /// Git repository state.
    Git,
    /// Project workspace layout.
    Workspace,
    /// Coding agent CLIs.
    Agents,
    /// OS and filesystem environment.
    Environment,
}
