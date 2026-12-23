//! [`CheckCategoryDto`].

use orch_domain::CheckCategory;
use serde::{Deserialize, Serialize};
use specta::Type;

/// Wire format for check category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum CheckCategoryDto {
    /// Toolchain probes.
    Toolchain,
    /// Git state.
    Git,
    /// Workspace layout.
    Workspace,
    /// Agent CLIs.
    Agents,
    /// Host environment.
    Environment,
}

impl From<CheckCategory> for CheckCategoryDto {
    fn from(value: CheckCategory) -> Self {
        match value {
            CheckCategory::Toolchain => Self::Toolchain,
            CheckCategory::Git => Self::Git,
            CheckCategory::Workspace => Self::Workspace,
            CheckCategory::Agents => Self::Agents,
            CheckCategory::Environment => Self::Environment,
        }
    }
}
