//! Output of reading a project file.

use orch_domain::ProjectFilePreview;

/// File preview payload.
pub struct ReadProjectFileOutput {
    /// Preview metadata and UTF-8 body.
    pub preview: ProjectFilePreview,
}
