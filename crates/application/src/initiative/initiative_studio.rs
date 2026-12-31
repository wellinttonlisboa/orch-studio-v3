//! Ports of the initiative context, held together for the use cases.

use std::sync::Arc;

use domain::{
    AdditionalRoot, AdditionalRootId, ChildCard, ChildCardStatus, Initiative, InitiativeId,
    InitiativeNote, LinkedChangeset, OverlayMode, SagaStep, saga_rollback,
};

use super::ports::{
    ChangesetHost, ContractChecker, ContractPlanner, ContractStore, InitiativeRepository,
    InitiativeWork,
};
use crate::activity::ports::ActivitySink;
use crate::shared::ports::{Clock, PortError};
use crate::workspace::ports::WorkspaceCatalog;

/// Everything an initiative use case needs from outside.
#[derive(Clone)]
pub struct InitiativeStudio {
    /// Initiatives.
    pub initiatives: Arc<dyn InitiativeRepository>,
    /// Workspaces.
    pub workspaces: Arc<dyn WorkspaceCatalog>,
    /// Contract files.
    pub contracts: Arc<dyn ContractStore>,
    /// Planning agent.
    pub planner: Arc<dyn ContractPlanner>,
    /// Contract checks.
    pub checker: Arc<dyn ContractChecker>,
    /// Cards, worktrees, and runs.
    pub work: Arc<dyn InitiativeWork>,
    /// Draft PRs.
    pub changeset: Arc<dyn ChangesetHost>,
    /// Activity bus.
    pub activity: Arc<dyn ActivitySink>,
    /// Clock.
    pub clock: Arc<dyn Clock>,
}

impl InitiativeStudio {
    /// Loads an initiative or answers that it is missing.
    pub async fn require(&self, id: &str) -> Result<Initiative, PortError> {
        let id = InitiativeId::new(id).map_err(PortError::rejected)?;
        self.initiatives
            .find(&id)
            .await?
            .ok_or_else(|| PortError::missing("initiative.not_found", id.as_str()))
    }

    /// Tells the activity bus.
    pub async fn tell(&self) {
        let _ = self.activity.tell(domain::ActivityEventKind::InitiativeChanged).await;
    }

    /// Drafts the contract and waits for a person.
    pub async fn draft_contract(&self, initiative: Initiative) -> Result<Initiative, PortError> {
        let dir = self.contracts.output_dir(initiative.id()).await?;
        let planned = self.planner.plan(&initiative, &dir).await?;
        self.contracts.write(initiative.id(), &planned.contracts).await?;
        let checks = self.checker.check(&planned.contracts, &planned.plan);
        let drafted = initiative
            .contract_drafted(planned.contracts, checks, planned.plan)
            .map_err(PortError::rejected)?
            .with_note(InitiativeNote::new(
                self.clock.unix_millis(),
                "initiative.activity.drafted",
                "",
            ));
        self.initiatives.save(&drafted).await?;
        self.tell().await;
        Ok(drafted)
    }

    /// Creates child cards after approval and starts wave 1.
    pub async fn start_coding(&self, initiative: Initiative) -> Result<Initiative, PortError> {
        let mut children = Vec::new();
        for child in initiative.children() {
            let card_id = self
                .work
                .create_card(child.project_id(), child.title(), initiative.prompt())
                .await?;
            let (path, branch) = self.work.ensure_worktree(child.project_id(), &card_id).await?;
            children.push(child.clone().attached(card_id, path, branch));
        }
        let started = initiative.with_children(children).with_note(InitiativeNote::new(
            self.clock.unix_millis(),
            "initiative.activity.approved",
            "",
        ));
        self.initiatives.save(&started).await?;
        self.advance(started).await
    }

    /// Starts ready waves, opens Draft PRs, and moves to review when every repo is done.
    pub async fn advance(&self, initiative: Initiative) -> Result<Initiative, PortError> {
        if initiative.status() != domain::InitiativeStatus::Running {
            return Ok(initiative);
        }
        let mut children = initiative.children().to_vec();
        for child in &mut children {
            if child.status() == ChildCardStatus::Implementing
                && let Some(card_id) = child.card_id()
                && self.work.card_done(child.project_id(), card_id).await?
            {
                *child = child.clone().with_status(ChildCardStatus::Done);
            }
        }
        let current = initiative.clone().with_children(children.clone());
        for child in &mut children {
            if child.status() != ChildCardStatus::Waiting || child.card_id().is_none() {
                continue;
            }
            if !deps_done(&current, child) {
                continue;
            }
            let extra = producer_roots(&current, child)?;
            let card_id = child.card_id().unwrap_or_default().to_owned();
            let run_id = self
                .work
                .start_run(
                    child.project_id(),
                    &card_id,
                    initiative.prompt(),
                    initiative.provider_slug(),
                    extra,
                )
                .await?;
            *child = child.clone().started(
                card_id,
                child.worktree_path().unwrap_or_default(),
                child.branch().unwrap_or_default(),
                Some(run_id),
            );
        }
        let previous = initiative.children().to_vec();
        let previous_drafts = initiative.changeset().entries().to_vec();
        let changeset = self.open_ready_drafts(&children, initiative.changeset()).await?;
        let mut next = initiative.with_children(children.clone()).with_changeset(changeset.clone());
        next = self.record_progress(next, &previous, previous_drafts.as_slice(), &changeset);
        next = self.record_registry(next).await?;
        let next = next.maybe_review();
        self.initiatives.save(&next).await?;
        self.tell().await;
        Ok(next)
    }

    fn record_progress(
        &self,
        mut next: Initiative,
        previous: &[ChildCard],
        previous_drafts: &[domain::ChangesetEntry],
        changeset: &LinkedChangeset,
    ) -> Initiative {
        let now = self.clock.unix_millis();
        let children = next.children().to_vec();
        for child in &children {
            let before = previous.iter().find(|own| own.project_id() == child.project_id());
            let was = before.map(ChildCard::status);
            if child.status() == ChildCardStatus::Implementing
                && was != Some(ChildCardStatus::Implementing)
            {
                next = next.with_note(InitiativeNote::new(
                    now,
                    "initiative.activity.started",
                    child.project_id(),
                ));
                for dep in child.depends_on() {
                    next = next.with_note(InitiativeNote::new(
                        now,
                        "initiative.activity.mounted",
                        format!("{}|{dep}", child.project_id()),
                    ));
                }
            }
            if child.status() == ChildCardStatus::Done && was != Some(ChildCardStatus::Done) {
                next = next.with_note(InitiativeNote::new(
                    now,
                    "initiative.activity.done",
                    child.project_id(),
                ));
            }
        }
        for entry in changeset.entries() {
            let Some(label) = entry.pull_request() else {
                continue;
            };
            let already = previous_drafts.iter().any(|own| {
                own.project_id() == entry.project_id() && own.pull_request() == Some(label)
            });
            if already {
                continue;
            }
            next = next.with_note(InitiativeNote::new(
                now,
                "initiative.activity.draftLinked",
                format!("{}|{label}", entry.project_id()),
            ));
        }
        next
    }

    async fn record_registry(&self, next: Initiative) -> Result<Initiative, PortError> {
        if next.registry_commit().is_some() {
            return Ok(next);
        }
        let Some(producer) = next.children().iter().find(|child| {
            child.producer() && child.status() == ChildCardStatus::Done && child.card_id().is_some()
        }) else {
            return Ok(next);
        };
        let Some(card_id) = producer.card_id() else {
            return Ok(next);
        };
        match self.work.head_commit(producer.project_id(), card_id).await {
            Ok(commit) => Ok(next.with_registry_commit(Some(commit))),
            Err(_) => Ok(next),
        }
    }

    async fn open_ready_drafts(
        &self,
        children: &[ChildCard],
        current: &LinkedChangeset,
    ) -> Result<LinkedChangeset, PortError> {
        let mut entries = current.entries().to_vec();
        if entries.is_empty() {
            for (index, child) in children.iter().enumerate() {
                let order = (index as u32) + 1;
                let merge_after = index
                    .checked_sub(1)
                    .and_then(|previous| children.get(previous))
                    .map(|own| own.project_id().to_owned());
                entries.push(domain::ChangesetEntry::new(
                    order,
                    child.project_id(),
                    child.title(),
                    merge_after,
                ));
            }
        }
        for child in children {
            if child.status() != ChildCardStatus::Done {
                continue;
            }
            let Some(index) = entries.iter().position(|own| own.project_id() == child.project_id())
            else {
                continue;
            };
            if entries[index].pull_request().is_some() {
                continue;
            }
            let branch = child.branch().unwrap_or("initiative");
            let label =
                self.changeset.open_draft(child.project_id(), branch, child.title()).await?;
            let (additions, deletions) = match child.card_id() {
                Some(card_id) => {
                    self.work.line_counts(child.project_id(), card_id).await.unwrap_or((0, 0))
                }
                None => (0, 0),
            };
            let order = entries[index].order();
            entries[index] = entries[index].clone().opened(
                child.card_id().unwrap_or_default(),
                label.clone(),
                "passed",
                additions,
                deletions,
            );
            if let Some(next) = entries.iter_mut().find(|own| own.order() == order + 1) {
                *next = next.clone().with_merge_after(Some(label));
            }
        }
        Ok(LinkedChangeset::with_entries(entries))
    }

    /// Stops every live run. Worktrees and Draft PRs stay.
    pub async fn stop_runs(&self, initiative: &Initiative) -> Result<(), PortError> {
        for child in initiative.children() {
            if let Some(run_id) = child.run_id() {
                let _ = self.work.stop_run(child.project_id(), run_id).await;
            }
        }
        Ok(())
    }

    /// Saga rollback: close Draft PRs, then remove worktrees, branches, and cards.
    pub async fn rollback(&self, initiative: &Initiative) -> Result<(), PortError> {
        self.stop_runs(initiative).await?;
        for step in saga_rollback(initiative.children(), initiative.changeset(), &[]) {
            match step {
                SagaStep::CloseDraftPr { project_id, pull_request } => {
                    let _ = self.changeset.close_draft(&project_id, &pull_request).await;
                }
                SagaStep::RemoveWorktree { project_id, card_id } => {
                    let _ = self.work.remove_worktree(&project_id, &card_id).await;
                    let _ = self.work.delete_card(&project_id, &card_id).await;
                }
                SagaStep::RemoveBranch { project_id, branch } => {
                    let _ = self.work.remove_branch(&project_id, &branch).await;
                }
                SagaStep::RevertQueued { .. } => {}
            }
        }
        Ok(())
    }
}

fn deps_done(initiative: &Initiative, child: &ChildCard) -> bool {
    child.depends_on().iter().all(|dep| {
        initiative
            .children()
            .iter()
            .find(|own| own.project_id() == dep)
            .is_some_and(|own| own.status() == ChildCardStatus::Done)
    })
}

fn producer_roots(
    initiative: &Initiative,
    child: &ChildCard,
) -> Result<Vec<AdditionalRoot>, PortError> {
    let mut roots = Vec::new();
    for dep in child.depends_on() {
        let Some(producer) = initiative.children().iter().find(|own| own.project_id() == dep)
        else {
            continue;
        };
        let Some(path) = producer.worktree_path() else {
            continue;
        };
        let id = AdditionalRootId::new(format!("initiative-{}-{}", initiative.id().as_str(), dep))
            .map_err(PortError::rejected)?;
        roots.push(
            AdditionalRoot::new(id, dep.clone(), path, true, OverlayMode::ReadOnlyMount)
                .map_err(PortError::rejected)?,
        );
    }
    Ok(roots)
}
