//! JSON payload of a stored initiative.

use domain::{
    ChangesetEntry, ChangesetEntryRestore, ChildCard, ChildCardRestore, ChildCardStatus,
    ContractCheck, ContractCheckKind, ContractKind, ExecutionPlan, Initiative, InitiativeId,
    InitiativeNote, InitiativeRestore, InitiativeStatus, InitiativeTitle, LinkedChangeset,
    PlanNode, SharedContract,
};
use serde::{Deserialize, Serialize};

use application::shared::ports::PortError;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(super) struct StoredInitiative {
    id: String,
    title: String,
    workspace_id: String,
    project_ids: Vec<String>,
    prompt: String,
    status: String,
    contracts: Vec<StoredContract>,
    checks: Vec<StoredCheck>,
    plan: Option<StoredPlan>,
    children: Vec<StoredChild>,
    changeset: Vec<StoredEntry>,
    feedback: Option<String>,
    provider_slug: String,
    created_at_unix_ms: u64,
    approved_at_unix_ms: Option<u64>,
    registry_commit: Option<String>,
    #[serde(default)]
    notes: Vec<StoredNote>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredNote {
    at_unix_ms: u64,
    code: String,
    subject: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredContract {
    kind: String,
    path: String,
    body: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredCheck {
    kind: String,
    passed: bool,
    detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredPlan {
    nodes: Vec<StoredNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredNode {
    project_id: String,
    title: String,
    depends_on: Vec<String>,
    producer: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredChild {
    project_id: String,
    card_id: Option<String>,
    title: String,
    wave: u32,
    producer: bool,
    depends_on: Vec<String>,
    status: String,
    worktree_path: Option<String>,
    branch: Option<String>,
    run_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredEntry {
    order: u32,
    project_id: String,
    card_id: Option<String>,
    title: String,
    pull_request: Option<String>,
    checks: String,
    additions: u32,
    deletions: u32,
    merge_after: Option<String>,
}

pub(super) fn from_domain(initiative: &Initiative) -> StoredInitiative {
    StoredInitiative {
        id: initiative.id().as_str().to_owned(),
        title: initiative.title().to_owned(),
        workspace_id: initiative.workspace_id().to_owned(),
        project_ids: initiative.project_ids().to_vec(),
        prompt: initiative.prompt().to_owned(),
        status: initiative.status().as_str().to_owned(),
        contracts: initiative
            .contracts()
            .iter()
            .map(|own| StoredContract {
                kind: own.kind().as_str().to_owned(),
                path: own.path().to_owned(),
                body: own.body().to_owned(),
            })
            .collect(),
        checks: initiative
            .checks()
            .iter()
            .map(|own| StoredCheck {
                kind: own.kind().as_str().to_owned(),
                passed: own.passed(),
                detail: own.detail().to_owned(),
            })
            .collect(),
        plan: initiative.plan().map(|plan| StoredPlan {
            nodes: plan
                .nodes()
                .iter()
                .map(|node| StoredNode {
                    project_id: node.project_id().to_owned(),
                    title: node.title().to_owned(),
                    depends_on: node.depends_on().to_vec(),
                    producer: node.producer(),
                })
                .collect(),
        }),
        children: initiative
            .children()
            .iter()
            .map(|child| StoredChild {
                project_id: child.project_id().to_owned(),
                card_id: child.card_id().map(str::to_owned),
                title: child.title().to_owned(),
                wave: child.wave(),
                producer: child.producer(),
                depends_on: child.depends_on().to_vec(),
                status: child.status().as_str().to_owned(),
                worktree_path: child.worktree_path().map(str::to_owned),
                branch: child.branch().map(str::to_owned),
                run_id: child.run_id().map(str::to_owned),
            })
            .collect(),
        changeset: initiative
            .changeset()
            .entries()
            .iter()
            .map(|entry| StoredEntry {
                order: entry.order(),
                project_id: entry.project_id().to_owned(),
                card_id: entry.card_id().map(str::to_owned),
                title: entry.title().to_owned(),
                pull_request: entry.pull_request().map(str::to_owned),
                checks: entry.checks().to_owned(),
                additions: entry.additions(),
                deletions: entry.deletions(),
                merge_after: entry.merge_after().map(str::to_owned),
            })
            .collect(),
        feedback: initiative.feedback().map(str::to_owned),
        provider_slug: initiative.provider_slug().to_owned(),
        created_at_unix_ms: initiative.created_at_unix_ms(),
        approved_at_unix_ms: initiative.approved_at_unix_ms(),
        registry_commit: initiative.registry_commit().map(str::to_owned),
        notes: initiative
            .notes()
            .iter()
            .map(|note| StoredNote {
                at_unix_ms: note.at_unix_ms(),
                code: note.code().to_owned(),
                subject: note.subject().to_owned(),
            })
            .collect(),
    }
}

pub(super) fn to_domain(stored: StoredInitiative) -> Result<Initiative, PortError> {
    let plan = match stored.plan {
        Some(plan) => {
            let nodes = plan
                .nodes
                .into_iter()
                .map(|node| {
                    PlanNode::new(node.project_id, node.title, node.depends_on, node.producer)
                })
                .collect();
            Some(ExecutionPlan::new(nodes, &stored.project_ids).map_err(PortError::rejected)?)
        }
        None => None,
    };
    let mut contracts = Vec::new();
    for own in stored.contracts {
        contracts.push(SharedContract::new(
            ContractKind::parse(&own.kind).map_err(PortError::rejected)?,
            own.path,
            own.body,
        ));
    }
    let mut checks = Vec::new();
    for own in stored.checks {
        let kind = ContractCheckKind::parse(&own.kind)
            .ok_or_else(|| PortError::unreadable("initiative.unreadable", own.kind))?;
        checks.push(ContractCheck::new(kind, own.passed, own.detail));
    }
    let children = stored
        .children
        .into_iter()
        .map(|child| {
            ChildCard::restore(ChildCardRestore {
                project_id: child.project_id,
                card_id: child.card_id,
                title: child.title,
                wave: child.wave,
                producer: child.producer,
                depends_on: child.depends_on,
                status: ChildCardStatus::parse(&child.status),
                worktree_path: child.worktree_path,
                branch: child.branch,
                run_id: child.run_id,
            })
        })
        .collect();
    let entries = stored
        .changeset
        .into_iter()
        .map(|entry| {
            ChangesetEntry::restore(ChangesetEntryRestore {
                order: entry.order,
                project_id: entry.project_id,
                card_id: entry.card_id,
                title: entry.title,
                pull_request: entry.pull_request,
                checks: entry.checks,
                additions: entry.additions,
                deletions: entry.deletions,
                merge_after: entry.merge_after,
            })
        })
        .collect();
    Ok(Initiative::restore(InitiativeRestore {
        id: InitiativeId::new(stored.id).map_err(PortError::rejected)?,
        title: InitiativeTitle::new(stored.title).map_err(PortError::rejected)?,
        workspace_id: stored.workspace_id,
        project_ids: stored.project_ids,
        prompt: stored.prompt,
        status: InitiativeStatus::parse(&stored.status).map_err(PortError::rejected)?,
        contracts,
        checks,
        plan,
        children,
        changeset: LinkedChangeset::with_entries(entries),
        feedback: stored.feedback,
        provider_slug: stored.provider_slug,
        created_at_unix_ms: stored.created_at_unix_ms,
        approved_at_unix_ms: stored.approved_at_unix_ms,
        registry_commit: stored.registry_commit,
        notes: stored
            .notes
            .into_iter()
            .map(|note| InitiativeNote::new(note.at_unix_ms, note.code, note.subject))
            .collect(),
    }))
}
