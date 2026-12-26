//! Preview rewind output.

use orch_domain::RewindPreview;

/// Dry-run rewind summary.
pub struct PreviewSessionRewindOutput {
    /// Preview payload.
    pub preview: RewindPreview,
}
