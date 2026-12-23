//! [`AnalyzeProjectQuery`].

/// Path to inspect on disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnalyzeProjectQuery {
    /// Workspace root directory.
    pub path: String,
}
