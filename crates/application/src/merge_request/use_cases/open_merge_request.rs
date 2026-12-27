//! [`OpenMergeRequestHandler`].

use domain::{GitBranchName, NewMergeRequest, ProjectId};

use super::get_card_merge_request::CardMergeRequestQuery;
use super::plan_merge_request::PlanMergeRequestHandler;
use crate::merge_request::ports::MergeRequestHost;
use crate::merge_request::services::ProjectHost;
use crate::shared::ports::PortError;

/// Opens the merge request of a card.
#[derive(Debug, Clone)]
pub struct OpenMergeRequestCommand {
    /// Project of the app.
    pub project_id: String,
    /// The card.
    pub card_id: String,
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Branch it goes to.
    pub target: String,
    /// Whether it is not ready yet.
    pub draft: bool,
}

/// Sends the branch of a card and opens its merge request.
pub struct OpenMergeRequestHandler<'a> {
    host: ProjectHost<'a>,
    merge_requests: &'a dyn MergeRequestHost,
    plans: PlanMergeRequestHandler<'a>,
}

impl<'a> OpenMergeRequestHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(
        host: ProjectHost<'a>,
        merge_requests: &'a dyn MergeRequestHost,
        plans: PlanMergeRequestHandler<'a>,
    ) -> Self {
        Self { host, merge_requests, plans }
    }

    /// Runs the use case and gives the number of the merge request.
    pub async fn handle(&self, command: OpenMergeRequestCommand) -> Result<u64, PortError> {
        let project_id = ProjectId::new(command.project_id.clone()).map_err(PortError::rejected)?;
        let card =
            CardMergeRequestQuery { project_id: command.project_id, card_id: command.card_id };
        let plan = self.plans.handle(card).await?;
        let target = GitBranchName::new(command.target).map_err(PortError::rejected)?;
        let new = NewMergeRequest::new(
            &command.title,
            &command.description,
            plan.source.clone(),
            target,
            command.draft,
        )
        .map_err(PortError::rejected)?;
        let nothing = || PortError::Refused {
            code: "merge_request.nothing_to_send",
            subject: plan.source.as_str().to_owned(),
        };
        let outgoing = plan.outgoing.ok_or_else(nothing)?;
        if outgoing.commits == 0 {
            return Err(nothing());
        }
        // Before anything is sent, the server has to know the person and have no other one.
        let (access, repository) = self.host.access(&project_id).await?;
        let branch = plan.source.as_str();
        let other = self.merge_requests.of_branch(&access, branch).await?;
        if let Some(own) = other.filter(|own| own.state == domain::MergeRequestState::Open) {
            return Err(PortError::Refused {
                code: "merge_request.already_open",
                subject: format!("!{}", own.number),
            });
        }
        self.host.git.send(&repository.folder, &repository.remote, &plan.source).await?;
        self.merge_requests.open(&access, &new).await
    }
}
