//! Registered projects.

mod sqlite_project_repository;
mod stored_project;

pub use sqlite_project_repository::{
    SqliteProjectRepository, default_config_dir, ensure_config_dir,
};
