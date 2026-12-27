//! Merge requests of the projects.

use super::Runtime;
use super::test_doubles::TestDoubles;
use application::merge_request::ports::{BranchGit, HostCli, MergeRequestHost};
use application::merge_request::services::ProjectHost;
use application::merge_request::use_cases::PlanMergeRequestHandler;
use application::shared::ports::PortError;
use infrastructure::merge_request::{CliBranchGit, GitLab, Glab};
use std::sync::Arc;

/// Merge requests of the projects.
pub(super) struct MergeRequestPorts {
    git: Arc<dyn BranchGit>,
    cli: Arc<dyn HostCli>,
    host: Arc<dyn MergeRequestHost>,
}

impl MergeRequestPorts {
    pub(super) fn wire(doubles: &TestDoubles) -> Result<Self, PortError> {
        let glab = Arc::new(Glab::default());
        let host: Arc<dyn MergeRequestHost> = match &doubles.merge_request_host {
            Some(own) => Arc::clone(own),
            None => Arc::new(GitLab::new(Arc::clone(&glab))?),
        };
        let cli: Arc<dyn HostCli> = match &doubles.host_cli {
            Some(own) => Arc::clone(own),
            None => glab,
        };
        Ok(Self { git: Arc::new(CliBranchGit), cli, host })
    }
}

impl Runtime {
    /// Server with the merge requests.
    #[must_use]
    pub fn merge_request_host(&self) -> &dyn MergeRequestHost {
        self.merge_request.host.as_ref()
    }

    /// Finds the server of each project, and how to enter there.
    #[must_use]
    pub fn project_host(&self) -> ProjectHost<'_> {
        ProjectHost {
            projects: self.projects(),
            config: self.project_config_reader(),
            inspector: self.git_workspace_inspector(),
            git: self.merge_request.git.as_ref(),
            cli: self.merge_request.cli.as_ref(),
            store: self.secret_store(),
            metadata: self.secret_metadata(),
        }
    }

    /// Tells what would go in the merge request of a card.
    #[must_use]
    pub fn merge_request_plans(&self) -> PlanMergeRequestHandler<'_> {
        PlanMergeRequestHandler::new(
            self.project_host(),
            self.worktree_specs(),
            self.worktree_git_sync(),
        )
    }
}
