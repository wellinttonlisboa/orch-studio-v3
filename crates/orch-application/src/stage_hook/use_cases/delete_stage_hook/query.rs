//! Delete stage hook query.

/// Input for deleting one stage hook.
pub struct DeleteStageHookQuery {
    /// Hook id token to remove.
    pub hook_id: String,
}
