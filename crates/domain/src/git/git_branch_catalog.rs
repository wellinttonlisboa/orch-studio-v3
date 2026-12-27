//! Branch names exposed for cmdk pickers during project setup.

/// Local and remote branch names for UI pickers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitBranchCatalog {
    local_branches: Vec<String>,
    remote_branches: Vec<String>,
    suggested_default_base_branch: Option<String>,
}

impl GitBranchCatalog {
    /// Catalog parts.
    #[must_use]
    pub fn new(
        local_branches: Vec<String>,
        remote_branches: Vec<String>,
        suggested_default_base_branch: Option<String>,
    ) -> Self {
        Self { local_branches, remote_branches, suggested_default_base_branch }
    }

    /// Local branch names.
    #[must_use]
    pub fn local_branches(&self) -> &[String] {
        &self.local_branches
    }

    /// Remote-tracking branch names.
    #[must_use]
    pub fn remote_branches(&self) -> &[String] {
        &self.remote_branches
    }

    /// Heuristic default integration branch.
    #[must_use]
    pub fn suggested_default_base_branch(&self) -> Option<&str> {
        self.suggested_default_base_branch.as_deref()
    }
}
