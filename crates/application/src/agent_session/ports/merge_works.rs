//! [`MergeWorks`].

use async_trait::async_trait;
use domain::{MergeWork, ProjectPath, SessionCopy};

use crate::shared::ports::PortError;

/// Changes what was decided until now.
pub type MergeWorkChange = Box<dyn FnOnce(&mut MergeWork) + Send>;

/// Keeps what was decided about the conflicts of a copy. It goes away with the copy.
#[async_trait]
pub trait MergeWorks: Send + Sync {
    /// What was decided until now.
    async fn load(&self, project: &ProjectPath, copy: &SessionCopy)
    -> Result<MergeWork, PortError>;

    /// Changes it, one change at a time, and gives it back.
    async fn change(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
        change: MergeWorkChange,
    ) -> Result<MergeWork, PortError>;
}
