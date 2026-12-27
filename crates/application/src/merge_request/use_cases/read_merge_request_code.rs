//! [`ReadMergeRequestCodeHandler`].

use domain::{MergeRequestCode, ProjectId};

use super::read_merge_request::ReadMergeRequestQuery;
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;

/// Reads what a merge request changes, and what was said about it.
pub struct ReadMergeRequestCodeHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
}

impl<'a> ReadMergeRequestCodeHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(host: ProjectHost<'a>, merge_requests: &'a dyn MergeRequestHost) -> Self {
        Self { host, merge_requests }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: ReadMergeRequestQuery,
    ) -> Result<MergeRequestCode, PortError> {
        let project_id = ProjectId::new(query.project_id).map_err(PortError::rejected)?;
        let (access, _) = self.host.access(&project_id).await?;
        self.merge_requests.code(&access, query.number).await
    }
}
