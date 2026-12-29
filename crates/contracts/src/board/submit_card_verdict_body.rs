//! Request body of the verdict.

use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SubmitCardVerdictBody {
    pub verdict: String,
    pub notes: Option<String>,
}
