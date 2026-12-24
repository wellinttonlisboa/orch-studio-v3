//! Output of listing project files.

use orch_domain::ProjectFileEntry;

/// Directory listing result.
pub struct ListProjectFilesOutput {
    /// Entries sorted by name (directories first).
    pub entries: Vec<ProjectFileEntry>,
}
