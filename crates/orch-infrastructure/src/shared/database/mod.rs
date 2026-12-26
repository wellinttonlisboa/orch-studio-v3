//! The database of this machine: everything the app records by itself.
//!
//! What people read, edit, or share stays in files: settings, MCP servers, picked agents, and the
//! `.orch-v3` folder of each project.

mod database_file;
mod previous_storage;
mod records;
mod schema;

pub use database_file::Database;
pub use previous_storage::{import_previous_storage, previous_home_dir};
pub use records::Records;
