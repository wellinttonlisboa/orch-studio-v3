//! File-backed project repository.

mod file_project_repository;
mod projects_file_schema;

pub use file_project_repository::{FileProjectRepository, ensure_config_dir};
