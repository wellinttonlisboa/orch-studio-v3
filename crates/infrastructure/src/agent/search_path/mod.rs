//! Search path hydration.

mod login_shell_path;
mod search_path_resolver;
mod well_known_dirs;
#[cfg(windows)]
mod windows_registry_path;

pub use search_path_resolver::{SearchPathResolver, is_valid_executable};
