//! [`MoveProjectBody`].

use serde::{Deserialize, Serialize};
use specta::Type;

/// Where the folder of a project is now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MoveProjectBody {
    /// The folder.
    pub path: String,
}
