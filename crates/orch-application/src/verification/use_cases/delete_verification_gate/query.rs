//! Delete verification gate query.

/// Input for deleting one verification gate.
pub struct DeleteVerificationGateQuery {
    /// Owning project id token.
    pub project_id: String,
    /// Gate id token to remove.
    pub gate_id: String,
}
