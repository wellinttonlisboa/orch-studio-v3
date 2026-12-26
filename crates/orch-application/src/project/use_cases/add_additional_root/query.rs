//! Query input for the use case.
/// Registers an additional workspace root for a project.
pub struct AddAdditionalRootQuery {
    /// Project identifier.
    pub project_id: String,
    /// Additional root identifier.
    pub id: String,
    /// Human-readable root label.
    pub label: String,
    /// Filesystem path for the root.
    pub path: String,
    /// Whether the root is read-only.
    pub read_only: bool,
    /// How the root is overlaid in the workspace.
    pub overlay_mode: String,
}
