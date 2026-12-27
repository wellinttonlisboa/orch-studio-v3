//! [`SearchPathPrograms`].

use std::path::PathBuf;

use application::system::ports::LocalPrograms;
use async_trait::async_trait;

use crate::agent::search_path::{SearchPathResolver, is_valid_executable};

/// Looks where the agents are looked for.
pub struct SearchPathPrograms;

#[async_trait]
impl LocalPrograms for SearchPathPrograms {
    async fn has(&self, name: &str) -> bool {
        find_program(name).await.is_some()
    }
}

/// The file of a program, wherever the terminal of the person would find it.
pub async fn find_program(name: &str) -> Option<PathBuf> {
    // npm writes scripts with the second ending on Windows.
    let endings = if cfg!(windows) { &[".exe", ".cmd"][..] } else { &[""][..] };
    let folders = SearchPathResolver::new().search_directories().await;
    let files = folders.iter().flat_map(|folder| {
        endings.iter().map(move |ending| folder.join(format!("{name}{ending}")))
    });
    files.into_iter().find(|file| is_valid_executable(file))
}
