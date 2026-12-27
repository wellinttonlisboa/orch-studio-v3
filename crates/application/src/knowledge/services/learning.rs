//! [`Learning`].

use domain::{
    AgentRunOwner, LearnMode, Memory, MemoryId, MemoryKind, MemoryOwner, MemoryProposal, ProjectId,
    learning_request,
};

use crate::knowledge::ports::{MemoryChoicesRepository, MemoryProposals, MemoryRepository};
use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::shared::unique_entity_id::unique_entity_id;

/// One stage of a card teaches little.
pub const MOST_OF_CARD: usize = 3;
/// A person reads them all.
pub const MOST_OF_CONVERSATION: usize = 6;

/// Something that an agent says it learned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Learned {
    /// What kind of thing it is.
    pub kind: MemoryKind,
    /// In its words.
    pub text: String,
    /// Id of a memory that is not true anymore, as the agent wrote it.
    pub replaces: Option<String>,
}

/// Takes what agents learned to the memory of a project, by way of a person.
#[derive(Clone, Copy)]
pub struct Learning<'a> {
    /// What is known.
    pub memories: &'a dyn MemoryRepository,
    /// What waits for a person.
    pub proposals: &'a dyn MemoryProposals,
    /// What the person wants to happen.
    pub choices: &'a dyn MemoryChoicesRepository,
    /// The moment of now.
    pub clock: &'a dyn Clock,
}

/// The same words with other spaces and capitals say the same.
fn plain(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}

impl Learning<'_> {
    /// What a person chose for a project.
    pub async fn mode(&self, project_id: &ProjectId) -> Result<LearnMode, PortError> {
        let own = self.choices.load(Some(project_id)).await?;
        Ok(own.over(self.choices.load(None).await?).learns())
    }

    /// What to ask the agent.
    pub async fn request(&self, project_id: &ProjectId, most: usize) -> Result<String, PortError> {
        Ok(learning_request(most, &self.memories.list(project_id).await?))
    }

    /// Takes in what an agent answered. What is known already, or has a credential, stays out.
    pub async fn take(
        &self,
        project_id: &ProjectId,
        origin: &AgentRunOwner,
        learned: Vec<Learned>,
    ) -> Result<(), PortError> {
        if learned.is_empty() {
            return Ok(());
        }
        let mode = self.mode(project_id).await?;
        let memories = self.memories.list(project_id).await?;
        let waiting = self.proposals.list(project_id).await?;
        let mut said: Vec<String> = memories.iter().map(|own| plain(own.text())).collect();
        said.extend(waiting.iter().map(|own| plain(own.text())));
        for own in learned.into_iter().take(MOST_OF_CONVERSATION) {
            let words = plain(&own.text);
            if said.contains(&words) {
                continue;
            }
            said.push(words);
            let now = domain_unix_ms(self.clock)?;
            let id = MemoryId::new(unique_entity_id("memory", now)).map_err(PortError::rejected)?;
            let known = |id: &String| memories.iter().find(|one| one.id().as_str() == id);
            let replaces = own.replaces.as_ref().and_then(known).map(|one| one.id().clone());
            let new = MemoryProposal::new(id, own.kind, &own.text, origin.clone(), replaces, now);
            // One with a password, or that says too much, is as if it was never said.
            let Ok(proposal) = new else { continue };
            if mode == LearnMode::Always && proposal.replaces().is_none() {
                // Nobody read it, so it does not go to the team.
                self.memories.save(project_id, &kept(&proposal, MemoryOwner::Person, now)?).await?;
            } else {
                self.proposals.save(project_id, &proposal).await?;
            }
        }
        Ok(())
    }
}

/// The memory that a proposal becomes.
pub(in crate::knowledge) fn kept(
    proposal: &MemoryProposal,
    owner: MemoryOwner,
    now_unix_ms: i64,
) -> Result<Memory, PortError> {
    let id = proposal.id().clone();
    Memory::new(id, owner, proposal.kind(), proposal.text(), now_unix_ms)
        .map(|own| own.learned_in(Some(proposal.origin().clone())))
        .map_err(PortError::rejected)
}
