//! What agents learned, for a person to decide: [`ListProposalsHandler`],
//! [`CorrectProposalHandler`], [`KeepProposalHandler`] and [`DiscardProposalHandler`].

use domain::{MemoryId, MemoryKind, MemoryOwner, MemoryProposal, ProjectId};

use crate::agent_session::ports::AgentSessionRepository;
use crate::board::ports::BoardRepository;
use crate::knowledge::ports::{MemoryProposals, MemoryRepository};
use crate::knowledge::services::{OriginTitles, kept};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};

/// A proposal, with what a person needs to decide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProposalView {
    /// The proposal.
    pub proposal: MemoryProposal,
    /// Title of where the agent learned it. None when it is gone.
    pub origin_title: Option<String>,
    /// What the memory that it says the opposite of says now.
    pub replaced_text: Option<String>,
}

/// Lists what waits for a person.
pub struct ListProposalsHandler<'a> {
    /// What waits.
    pub proposals: &'a dyn MemoryProposals,
    /// What is known.
    pub memories: &'a dyn MemoryRepository,
    /// Titles of cards.
    pub boards: &'a dyn BoardRepository,
    /// Titles of conversations.
    pub sessions: &'a dyn AgentSessionRepository,
}

impl ListProposalsHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, project_id: String) -> Result<Vec<ProposalView>, PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let memories = self.memories.list(&project_id).await?;
        let mut titles = OriginTitles::new(self.boards, self.sessions);
        let mut views = Vec::new();
        for proposal in self.proposals.list(&project_id).await? {
            let origin_title = titles.of(&project_id, proposal.origin()).await;
            let replaced = memories.iter().find(|own| Some(own.id()) == proposal.replaces());
            let replaced_text = replaced.map(|own| own.text().to_owned());
            views.push(ProposalView { proposal, origin_title, replaced_text });
        }
        Ok(views)
    }
}

async fn find(
    proposals: &dyn MemoryProposals,
    project_id: String,
    id: &str,
) -> Result<(ProjectId, MemoryProposal), PortError> {
    let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
    let all = proposals.list(&project_id).await?;
    let own = all.into_iter().find(|own| own.id().as_str() == id);
    Ok((project_id, own.ok_or_else(|| PortError::missing("knowledge.not_found", ""))?))
}

/// Changes what a proposal says, before anybody keeps it.
pub struct CorrectProposalHandler<'a> {
    /// What waits.
    pub proposals: &'a dyn MemoryProposals,
}

impl CorrectProposalHandler<'_> {
    /// Runs the use case.
    pub async fn handle(
        &self,
        project_id: String,
        id: String,
        kind: &str,
        text: &str,
    ) -> Result<(), PortError> {
        let (project_id, mut own) = find(self.proposals, project_id, &id).await?;
        let kind = MemoryKind::parse(kind).map_err(PortError::rejected)?;
        own.correct(kind, text).map_err(PortError::rejected)?;
        self.proposals.save(&project_id, &own).await
    }
}

/// Keeps a proposal as a memory.
pub struct KeepProposalHandler<'a> {
    /// What waits.
    pub proposals: &'a dyn MemoryProposals,
    /// What is known.
    pub memories: &'a dyn MemoryRepository,
    /// The moment of now.
    pub clock: &'a dyn Clock,
}

impl KeepProposalHandler<'_> {
    /// Runs the use case. One that says the opposite of a memory takes its place, with who has it;
    /// any other goes to the team, or to the person while the project has no place for the team.
    pub async fn handle(&self, project_id: String, id: String) -> Result<(), PortError> {
        let (project_id, own) = find(self.proposals, project_id, &id).await?;
        let now = domain_unix_ms(self.clock)?;
        let memories = self.memories.list(&project_id).await?;
        let replaced = memories.into_iter().find(|one| Some(one.id()) == own.replaces());
        if let Some(mut memory) = replaced {
            let owner = memory.owner();
            memory.correct(owner, own.kind(), own.text(), now).map_err(PortError::rejected)?;
            let memory = memory.learned_in(Some(own.origin().clone()));
            self.memories.save(&project_id, &memory).await?;
        } else {
            match self.memories.save(&project_id, &kept(&own, MemoryOwner::Team, now)?).await {
                Err(PortError::Refused { code: "project.not_prepared", .. }) => {
                    let memory = kept(&own, MemoryOwner::Person, now)?;
                    self.memories.save(&project_id, &memory).await?;
                }
                done => done?,
            }
        }
        self.proposals.delete(&project_id, own.id()).await
    }
}

/// Lets go of a proposal.
pub struct DiscardProposalHandler<'a> {
    /// What waits.
    pub proposals: &'a dyn MemoryProposals,
}

impl DiscardProposalHandler<'_> {
    /// Runs the use case.
    pub async fn handle(&self, project_id: String, id: String) -> Result<(), PortError> {
        let project_id = ProjectId::new(project_id).map_err(PortError::rejected)?;
        let id = MemoryId::new(id).map_err(PortError::rejected)?;
        self.proposals.delete(&project_id, &id).await
    }
}
