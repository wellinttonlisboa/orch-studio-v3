//! [`Initiative`] aggregate.

use super::{
    ChildCard, ChildCardStatus, ContractCheck, ExecutionPlan, InitiativeError, InitiativeId,
    InitiativeNote, InitiativeRestore, InitiativeStatus, InitiativeTitle, LinkedChangeset,
    SharedContract, checks_passed, wave_of,
};

/// Cross-project work: contract, waves of child cards, and a linked changeset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Initiative {
    id: InitiativeId,
    title: InitiativeTitle,
    workspace_id: String,
    project_ids: Vec<String>,
    prompt: String,
    status: InitiativeStatus,
    contracts: Vec<SharedContract>,
    checks: Vec<ContractCheck>,
    plan: Option<ExecutionPlan>,
    children: Vec<ChildCard>,
    changeset: LinkedChangeset,
    feedback: Option<String>,
    provider_slug: String,
    created_at_unix_ms: u64,
    approved_at_unix_ms: Option<u64>,
    registry_commit: Option<String>,
    notes: Vec<InitiativeNote>,
}

impl Initiative {
    /// Starts planning. No child card exists yet.
    pub fn create(
        id: InitiativeId,
        title: InitiativeTitle,
        workspace_id: impl Into<String>,
        project_ids: Vec<String>,
        prompt: impl Into<String>,
        provider_slug: impl Into<String>,
        created_at_unix_ms: u64,
    ) -> Result<Self, InitiativeError> {
        if project_ids.len() < 2 {
            return Err(InitiativeError::InvalidPlan("too few".to_owned()));
        }
        Ok(Self {
            id,
            title,
            workspace_id: workspace_id.into(),
            project_ids,
            prompt: prompt.into(),
            status: InitiativeStatus::Planning,
            contracts: Vec::new(),
            checks: Vec::new(),
            plan: None,
            children: Vec::new(),
            changeset: LinkedChangeset::empty(),
            feedback: None,
            provider_slug: provider_slug.into(),
            created_at_unix_ms,
            approved_at_unix_ms: None,
            registry_commit: None,
            notes: Vec::new(),
        })
    }

    /// Rebuilds a stored initiative.
    #[must_use]
    pub fn restore(fields: InitiativeRestore) -> Self {
        Self {
            id: fields.id,
            title: fields.title,
            workspace_id: fields.workspace_id,
            project_ids: fields.project_ids,
            prompt: fields.prompt,
            status: fields.status,
            contracts: fields.contracts,
            checks: fields.checks,
            plan: fields.plan,
            children: fields.children,
            changeset: fields.changeset,
            feedback: fields.feedback,
            provider_slug: fields.provider_slug,
            created_at_unix_ms: fields.created_at_unix_ms,
            approved_at_unix_ms: fields.approved_at_unix_ms,
            registry_commit: fields.registry_commit,
            notes: fields.notes,
        }
    }

    /// Records the drafted contract and waits for a person. Child cards stay unstarted.
    pub fn contract_drafted(
        mut self,
        contracts: Vec<SharedContract>,
        checks: Vec<ContractCheck>,
        plan: ExecutionPlan,
    ) -> Result<Self, InitiativeError> {
        self.require(InitiativeStatus::Planning)?;
        let waves = plan.waves().to_vec();
        self.children = plan
            .nodes()
            .iter()
            .map(|node| {
                ChildCard::planned(
                    node.project_id(),
                    node.title(),
                    wave_of(&waves, node.project_id()),
                    node.producer(),
                    node.depends_on().to_vec(),
                )
            })
            .collect();
        self.contracts = contracts;
        self.checks = checks;
        self.plan = Some(plan);
        self.status = InitiativeStatus::AwaitingContractApproval;
        self.feedback = None;
        Ok(self)
    }

    /// Sends the contract back to the planning agent.
    pub fn request_changes(mut self, feedback: impl Into<String>) -> Result<Self, InitiativeError> {
        self.require(InitiativeStatus::AwaitingContractApproval)?;
        let feedback = feedback.into();
        if feedback.trim().is_empty() {
            return Err(InitiativeError::FeedbackRequired);
        }
        self.feedback = Some(feedback);
        self.status = InitiativeStatus::Planning;
        Ok(self)
    }

    /// Approves the contract. Coding may start after this.
    pub fn approve_contract(mut self, approved_at_unix_ms: u64) -> Result<Self, InitiativeError> {
        self.require(InitiativeStatus::AwaitingContractApproval)?;
        if !checks_passed(&self.checks) {
            return Err(InitiativeError::ChecksFailed);
        }
        self.status = InitiativeStatus::Running;
        self.approved_at_unix_ms = Some(approved_at_unix_ms);
        Ok(self)
    }

    /// Replaces child cards after they start or finish.
    #[must_use]
    pub fn with_children(mut self, children: Vec<ChildCard>) -> Self {
        self.children = children;
        self
    }

    /// Replaces the linked changeset.
    #[must_use]
    pub fn with_changeset(mut self, changeset: LinkedChangeset) -> Self {
        self.changeset = changeset;
        self
    }

    /// Records the producer commit shown on the running screen.
    #[must_use]
    pub fn with_registry_commit(mut self, commit: Option<String>) -> Self {
        self.registry_commit = commit;
        self
    }

    /// Appends a recorded fact.
    #[must_use]
    pub fn with_note(mut self, note: InitiativeNote) -> Self {
        self.notes.push(note);
        self
    }

    /// Moves to reviewing when every child is done.
    #[must_use]
    pub fn maybe_review(mut self) -> Self {
        if self.status == InitiativeStatus::Running
            && !self.children.is_empty()
            && self.children.iter().all(|child| child.status() == ChildCardStatus::Done)
        {
            self.status = InitiativeStatus::ReviewingChangeset;
        }
        self
    }

    /// Marks the changeset reviewed.
    pub fn mark_done(mut self) -> Result<Self, InitiativeError> {
        self.require(InitiativeStatus::ReviewingChangeset)?;
        self.status = InitiativeStatus::Done;
        Ok(self)
    }

    /// Stops every agent. Worktrees and Draft PRs stay.
    pub fn stop(mut self) -> Result<Self, InitiativeError> {
        if !matches!(
            self.status,
            InitiativeStatus::Running
                | InitiativeStatus::Planning
                | InitiativeStatus::ReviewingChangeset
        ) {
            return Err(InitiativeError::IllegalTransition(self.status.as_str().to_owned()));
        }
        self.children = self
            .children
            .into_iter()
            .map(|child| {
                if child.status() == ChildCardStatus::Done {
                    child
                } else {
                    child.with_status(ChildCardStatus::Stopped)
                }
            })
            .collect();
        self.status = InitiativeStatus::Stopped;
        Ok(self)
    }

    /// Marks the initiative canceled after the saga ran.
    pub fn cancel(mut self) -> Result<Self, InitiativeError> {
        if matches!(self.status, InitiativeStatus::Done | InitiativeStatus::Canceled) {
            return Err(InitiativeError::IllegalTransition(self.status.as_str().to_owned()));
        }
        self.status = InitiativeStatus::Canceled;
        Ok(self)
    }

    fn require(&self, expected: InitiativeStatus) -> Result<(), InitiativeError> {
        if self.status == expected {
            Ok(())
        } else {
            Err(InitiativeError::IllegalTransition(self.status.as_str().to_owned()))
        }
    }

    /// Id.
    #[must_use]
    pub fn id(&self) -> &InitiativeId {
        &self.id
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        self.title.as_str()
    }

    /// Workspace.
    #[must_use]
    pub fn workspace_id(&self) -> &str {
        &self.workspace_id
    }

    /// Members.
    #[must_use]
    pub fn project_ids(&self) -> &[String] {
        &self.project_ids
    }

    /// Prompt.
    #[must_use]
    pub fn prompt(&self) -> &str {
        &self.prompt
    }

    /// Status.
    #[must_use]
    pub const fn status(&self) -> InitiativeStatus {
        self.status
    }

    /// Contracts.
    #[must_use]
    pub fn contracts(&self) -> &[SharedContract] {
        &self.contracts
    }

    /// Checks.
    #[must_use]
    pub fn checks(&self) -> &[ContractCheck] {
        &self.checks
    }

    /// Plan.
    #[must_use]
    pub fn plan(&self) -> Option<&ExecutionPlan> {
        self.plan.as_ref()
    }

    /// Children.
    #[must_use]
    pub fn children(&self) -> &[ChildCard] {
        &self.children
    }

    /// Changeset.
    #[must_use]
    pub fn changeset(&self) -> &LinkedChangeset {
        &self.changeset
    }

    /// Last feedback.
    #[must_use]
    pub fn feedback(&self) -> Option<&str> {
        self.feedback.as_deref()
    }

    /// CLI.
    #[must_use]
    pub fn provider_slug(&self) -> &str {
        &self.provider_slug
    }

    /// Created at.
    #[must_use]
    pub const fn created_at_unix_ms(&self) -> u64 {
        self.created_at_unix_ms
    }

    /// Approved at.
    #[must_use]
    pub const fn approved_at_unix_ms(&self) -> Option<u64> {
        self.approved_at_unix_ms
    }

    /// Registry commit.
    #[must_use]
    pub fn registry_commit(&self) -> Option<&str> {
        self.registry_commit.as_deref()
    }

    /// Recorded facts, oldest first.
    #[must_use]
    pub fn notes(&self) -> &[InitiativeNote] {
        &self.notes
    }

    /// How many child cards are done.
    #[must_use]
    pub fn repos_done(&self) -> usize {
        self.children.iter().filter(|child| child.status() == ChildCardStatus::Done).count()
    }

    /// Current wave: the lowest wave that is not done, or the last wave.
    #[must_use]
    pub fn current_wave(&self) -> u32 {
        self.children
            .iter()
            .filter(|child| child.status() != ChildCardStatus::Done)
            .map(ChildCard::wave)
            .min()
            .or_else(|| self.children.iter().map(ChildCard::wave).max())
            .unwrap_or(1)
    }
}

#[cfg(test)]
mod tests {
    use super::Initiative;
    use crate::{
        ContractCheck, ContractCheckKind, ContractKind, ExecutionPlan, InitiativeId,
        InitiativeStatus, InitiativeTitle, SharedContract,
    };

    fn planning() -> Initiative {
        Initiative::create(
            InitiativeId::from_sequence(12).expect("id"),
            InitiativeTitle::new("Pix Automatico v2").expect("title"),
            "sansys",
            vec!["sansys-shared".into(), "sansys-pay".into(), "sansys-agency".into()],
            "Pix Automatico v2",
            "claude_code",
            1,
        )
        .expect("initiative")
    }

    fn drafted(initiative: Initiative) -> Initiative {
        let plan = ExecutionPlan::producer_first(
            initiative.project_ids(),
            &["Publish".into(), "Implement".into(), "Add".into()],
        )
        .expect("plan");
        initiative
            .contract_drafted(
                vec![SharedContract::new(
                    ContractKind::OpenApi,
                    "contracts/openapi.yaml",
                    "openapi: 3.1.0\npaths: {}\n",
                )],
                vec![
                    ContractCheck::new(ContractCheckKind::OpenApiValid, true, "ok"),
                    ContractCheck::new(ContractCheckKind::AvroBackwardCompatible, true, "ok"),
                    ContractCheck::new(ContractCheckKind::DagAcyclic, true, "ok"),
                ],
                plan,
            )
            .expect("draft")
    }

    #[test]
    fn coding_waits_for_contract_approval() {
        let drafted = drafted(planning());
        assert_eq!(drafted.status(), InitiativeStatus::AwaitingContractApproval);
        assert!(drafted.children().iter().all(|child| child.card_id().is_none()));
        assert!(drafted.approve_contract(2).is_ok());
        assert!(planning().approve_contract(2).is_err());
    }

    #[test]
    fn request_changes_returns_to_planning() {
        let next = drafted(planning()).request_changes("fix the schema").expect("changes");
        assert_eq!(next.status(), InitiativeStatus::Planning);
        assert_eq!(next.feedback(), Some("fix the schema"));
    }

    #[test]
    fn stop_keeps_the_initiative_open() {
        let running = drafted(planning()).approve_contract(2).expect("run");
        let stopped = running.stop().expect("stop");
        assert_eq!(stopped.status(), InitiativeStatus::Stopped);
        assert!(stopped.status().is_open());
    }
}
