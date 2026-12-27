//! [`ProjectFileFinder`].

use async_trait::async_trait;
use domain::{ProjectFileEntry, ProjectPath};

use crate::shared::ports::PortError;

/// Finds files anywhere in a project.
#[async_trait]
pub trait ProjectFileFinder: Send + Sync {
    /// Files and folders with all of `words` in their paths, the best ones first. What Git ignores
    /// stays out.
    async fn find(
        &self,
        project_path: &ProjectPath,
        words: &str,
        most: usize,
    ) -> Result<Vec<ProjectFileEntry>, PortError>;
}
