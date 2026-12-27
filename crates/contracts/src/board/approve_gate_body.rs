//! Approve human gate request body.

use serde::Deserialize;
use specta::Type;

#[derive(Debug, Clone, Deserialize, Type)]
pub struct ApproveGateBody {
    pub gate: String,
}
