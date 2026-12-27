//! Carries over what the app stored when it was called Orch Studio: its configuration folder and
//! the folder it keeps in each project. Remove it once every machine has opened the new version.

mod config_dir;
mod project_dir;

pub use config_dir::adopt_config_dir;
pub use project_dir::adopt_project_dir;

use std::path::Path;

use application::shared::ports::PortError;

/// Previous name of [`domain::PROJECT_DIR`].
pub const PREVIOUS_PROJECT_DIR: &str = ".orch-v3";

fn failed(action: &str, path: &Path, error: &std::io::Error) -> PortError {
    PortError::Io(format!("{action} {}: {error}", path.display()))
}

#[cfg(test)]
mod tests;
