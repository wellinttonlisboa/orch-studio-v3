//! [`RepairProjectBody`].

use serde::{Deserialize, Serialize};
use specta::Type;

use super::check_remedy_dto::CheckRemedyDto;

/// What to do about a problem of a project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct RepairProjectBody {
    /// Only what the app does by itself.
    pub remedy: CheckRemedyDto,
}
