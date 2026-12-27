//! Workspace SQLite read model (derived, rebuildable).

mod error;
mod read_model_status;
mod search_hit_kind;
mod workspace_search_hit;

pub use error::ReadModelError;
pub use read_model_status::ReadModelStatus;
pub use search_hit_kind::SearchHitKind;
pub use workspace_search_hit::WorkspaceSearchHit;
