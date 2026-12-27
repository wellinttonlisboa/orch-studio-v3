//! [`SearchPathPrograms`].

use application::system::ports::LocalPrograms;
use async_trait::async_trait;

use crate::agent::search_path::{SearchPathResolver, is_valid_executable};

/// Looks where the agents are looked for.
pub struct SearchPathPrograms;

#[async_trait]
impl LocalPrograms for SearchPathPrograms {
    async fn has(&self, name: &str) -> bool {
        let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
        // npm writes scripts with this ending on Windows.
        let script = format!("{name}.cmd");
        let directories = SearchPathResolver::new().search_directories().await;
        directories.iter().any(|directory| {
            is_valid_executable(&directory.join(&file))
                || (cfg!(windows) && is_valid_executable(&directory.join(&script)))
        })
    }
}
