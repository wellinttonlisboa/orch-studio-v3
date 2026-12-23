//! Derived SQLite workspace read model.

mod read_model_sources;
mod sqlite_workspace_read_model;
mod workspace_index_paths;

pub use read_model_sources::ReadModelSources;
pub use sqlite_workspace_read_model::SqliteWorkspaceReadModel;
pub use workspace_index_paths::workspace_index_db_path;
