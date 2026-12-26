//! [`CountVaultSecretsForHubOutput`].

/// Global and project-scoped secret counts.
pub struct CountVaultSecretsForHubOutput {
    /// Global vault entries.
    pub global_secret_count: u32,
    /// Project-scoped entries.
    pub project_secret_count: u32,
}
