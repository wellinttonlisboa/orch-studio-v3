use orch_domain::GitStatus;
/// Result payload.
pub struct GetProjectGitStatusOutput {
    pub status: GitStatus,
}
