//! Initiative planning, approval, stop, and cancel.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use domain::{
    ActivityEventKind, AdditionalRoot, ChangesetEntry, ChildCardStatus, ContractCheck,
    ContractCheckKind, ContractKind, ExecutionPlan, Initiative, InitiativeId, InitiativeStatus,
    LinkedChangeset, SharedContract, Workspace, WorkspaceId, WorkspaceName,
};

use super::InitiativeStudio;
use super::PlannedContract;
use super::ports::{
    ChangesetHost, ContractChecker, ContractPlanner, ContractStore, InitiativeRepository,
    InitiativeWork,
};
use super::use_cases::{
    ApproveInitiativeContractHandler, CancelInitiativeHandler, CancelInitiativeQuery,
    CreateInitiativeHandler, CreateInitiativeQuery, RequestInitiativeChangesHandler,
    RequestInitiativeChangesQuery, StopInitiativeHandler,
};
use crate::activity::ports::ActivitySink;
use crate::shared::ports::{Clock, PortError};
use crate::workspace::ports::WorkspaceCatalog;

struct FixedClock;

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        "2026-01-01T00:00:00Z".to_owned()
    }

    fn unix_millis(&self) -> u64 {
        1_700_000_000_000
    }
}

struct QuietSink;

#[async_trait]
impl ActivitySink for QuietSink {
    async fn tell(&self, _kind: ActivityEventKind) -> Result<(), PortError> {
        Ok(())
    }
}

struct MemoryWorkspaces {
    workspace: Workspace,
}

#[async_trait]
impl WorkspaceCatalog for MemoryWorkspaces {
    async fn list(&self) -> Result<Vec<Workspace>, PortError> {
        Ok(vec![self.workspace.clone()])
    }

    async fn find(&self, id: &WorkspaceId) -> Result<Option<Workspace>, PortError> {
        Ok((self.workspace.id() == id).then(|| self.workspace.clone()))
    }

    async fn save(&self, _workspace: &Workspace) -> Result<(), PortError> {
        Ok(())
    }

    async fn remove(&self, _id: &WorkspaceId) -> Result<(), PortError> {
        Ok(())
    }
}

struct MemoryInitiatives {
    items: Mutex<Vec<Initiative>>,
}

#[async_trait]
impl InitiativeRepository for MemoryInitiatives {
    async fn list(&self) -> Result<Vec<Initiative>, PortError> {
        Ok(self.items.lock().expect("initiatives").clone())
    }

    async fn find(&self, id: &InitiativeId) -> Result<Option<Initiative>, PortError> {
        Ok(self.items.lock().expect("initiatives").iter().find(|own| own.id() == id).cloned())
    }

    async fn next_sequence(&self) -> Result<u64, PortError> {
        Ok(self.items.lock().expect("initiatives").len() as u64 + 1)
    }

    async fn save(&self, initiative: &Initiative) -> Result<(), PortError> {
        let mut items = self.items.lock().expect("initiatives");
        items.retain(|own| own.id() != initiative.id());
        items.push(initiative.clone());
        drop(items);
        Ok(())
    }
}

struct MemoryContracts {
    items: Mutex<Vec<SharedContract>>,
}

#[async_trait]
impl ContractStore for MemoryContracts {
    async fn output_dir(&self, id: &InitiativeId) -> Result<String, PortError> {
        Ok(format!("/tmp/{}", id.as_str()))
    }

    async fn read(&self, _id: &InitiativeId) -> Result<Vec<SharedContract>, PortError> {
        Ok(self.items.lock().expect("contracts").clone())
    }

    async fn write(
        &self,
        _id: &InitiativeId,
        contracts: &[SharedContract],
    ) -> Result<(), PortError> {
        *self.items.lock().expect("contracts") = contracts.to_vec();
        Ok(())
    }
}

struct FixturePlanner;

#[async_trait]
impl ContractPlanner for FixturePlanner {
    async fn plan(
        &self,
        initiative: &Initiative,
        _output_dir: &str,
    ) -> Result<PlannedContract, PortError> {
        let titles: Vec<String> =
            initiative.project_ids().iter().map(|id| format!("Work in {id}")).collect();
        let plan = ExecutionPlan::producer_first(initiative.project_ids(), &titles)
            .map_err(PortError::rejected)?;
        Ok(PlannedContract {
            contracts: vec![
                SharedContract::new(
                    ContractKind::OpenApi,
                    "contracts/openapi.yaml",
                    "openapi: 3.1.0\ninfo:\n  title: Pix\n  version: 1.0.0\npaths:\n  /v2/pix:\n    post:\n      operationId: createPix\n      responses:\n        '201':\n          description: created\n",
                ),
                SharedContract::new(
                    ContractKind::Avro,
                    "contracts/event.avsc",
                    "{\"type\":\"record\",\"name\":\"PixAuthorizationCreated\",\"fields\":[{\"name\":\"id\",\"type\":\"string\"}]}",
                ),
                SharedContract::new(
                    ContractKind::Types,
                    "contracts/types.ts",
                    "export type Pix = { id: string };\n",
                ),
            ],
            plan,
        })
    }
}

struct PassingChecker;

impl ContractChecker for PassingChecker {
    fn check(&self, _contracts: &[SharedContract], plan: &ExecutionPlan) -> Vec<ContractCheck> {
        vec![
            ContractCheck::new(ContractCheckKind::OpenApiValid, true, "ok"),
            ContractCheck::new(ContractCheckKind::AvroBackwardCompatible, true, "ok"),
            ContractCheck::new(
                ContractCheckKind::DagAcyclic,
                true,
                format!("{} cards · {} waves", plan.nodes().len(), plan.waves().len()),
            ),
        ]
    }
}

struct FakeWork {
    cards: Mutex<Vec<String>>,
    done: Mutex<bool>,
    removed: Mutex<Vec<String>>,
}

#[async_trait]
impl InitiativeWork for FakeWork {
    async fn create_card(
        &self,
        project_id: &str,
        _title: &str,
        _description: &str,
    ) -> Result<String, PortError> {
        let id = format!("card-{project_id}");
        self.cards.lock().expect("cards").push(id.clone());
        Ok(id)
    }

    async fn ensure_worktree(
        &self,
        project_id: &str,
        card_id: &str,
    ) -> Result<(String, String), PortError> {
        Ok((format!("/tmp/{project_id}/{card_id}"), format!("initiative/{card_id}")))
    }

    async fn start_run(
        &self,
        _project_id: &str,
        card_id: &str,
        _prompt: &str,
        _provider_slug: &str,
        extra_roots: Vec<AdditionalRoot>,
    ) -> Result<String, PortError> {
        if extra_roots.iter().any(|root| !root.read_only()) {
            return Err(PortError::invalid("initiative.mount_writable", card_id));
        }
        Ok(format!("run-{card_id}"))
    }

    async fn stop_run(&self, _project_id: &str, _run_id: &str) -> Result<(), PortError> {
        Ok(())
    }

    async fn card_done(&self, _project_id: &str, _card_id: &str) -> Result<bool, PortError> {
        Ok(*self.done.lock().expect("done"))
    }

    async fn line_counts(
        &self,
        _project_id: &str,
        _card_id: &str,
    ) -> Result<(u32, u32), PortError> {
        Ok((4, 1))
    }

    async fn head_commit(&self, _project_id: &str, _card_id: &str) -> Result<String, PortError> {
        Ok("a41c9e2".to_owned())
    }

    async fn remove_worktree(&self, _project_id: &str, card_id: &str) -> Result<(), PortError> {
        self.removed.lock().expect("removed").push(card_id.to_owned());
        Ok(())
    }

    async fn remove_branch(&self, _project_id: &str, _branch: &str) -> Result<(), PortError> {
        Ok(())
    }

    async fn delete_card(&self, _project_id: &str, _card_id: &str) -> Result<(), PortError> {
        Ok(())
    }
}

struct FakeChangeset {
    opened: Mutex<Vec<String>>,
    closed: Mutex<Vec<String>>,
}

#[async_trait]
impl ChangesetHost for FakeChangeset {
    async fn open_draft(
        &self,
        project_id: &str,
        _branch: &str,
        _title: &str,
    ) -> Result<String, PortError> {
        let label = format!("Draft PR {project_id}");
        self.opened.lock().expect("opened").push(label.clone());
        Ok(label)
    }

    async fn close_draft(&self, _project_id: &str, pull_request: &str) -> Result<(), PortError> {
        self.closed.lock().expect("closed").push(pull_request.to_owned());
        Ok(())
    }
}

fn studio(done: bool) -> (InitiativeStudio, Arc<FakeWork>, Arc<FakeChangeset>) {
    let work = Arc::new(FakeWork {
        cards: Mutex::new(Vec::new()),
        done: Mutex::new(done),
        removed: Mutex::new(Vec::new()),
    });
    let changeset =
        Arc::new(FakeChangeset { opened: Mutex::new(Vec::new()), closed: Mutex::new(Vec::new()) });
    let studio = InitiativeStudio {
        initiatives: Arc::new(MemoryInitiatives { items: Mutex::new(Vec::new()) }),
        workspaces: Arc::new(MemoryWorkspaces {
            workspace: Workspace::new(
                WorkspaceId::new("sansys").expect("id"),
                WorkspaceName::new("Sansys").expect("name"),
                vec!["sansys-shared".into(), "sansys-pay".into(), "sansys-agency".into()],
            )
            .expect("workspace"),
        }),
        contracts: Arc::new(MemoryContracts { items: Mutex::new(Vec::new()) }),
        planner: Arc::new(FixturePlanner),
        checker: Arc::new(PassingChecker),
        work: work.clone(),
        changeset: changeset.clone(),
        activity: Arc::new(QuietSink),
        clock: Arc::new(FixedClock),
    };
    (studio, work, changeset)
}

fn create_query() -> CreateInitiativeQuery {
    CreateInitiativeQuery {
        title: "Pix Automatico v2".into(),
        workspace_id: "sansys".into(),
        project_ids: vec!["sansys-shared".into(), "sansys-pay".into(), "sansys-agency".into()],
        prompt: "Pix Automatico v2".into(),
        provider_slug: "claude_code".into(),
    }
}

#[tokio::test]
async fn create_drafts_the_contract_and_starts_no_card() {
    let (studio, work, _) = studio(false);
    let initiative =
        CreateInitiativeHandler::new(&studio).handle(create_query()).await.expect("create");
    assert_eq!(initiative.status(), InitiativeStatus::AwaitingContractApproval);
    assert!(initiative.children().iter().all(|child| child.card_id().is_none()));
    assert!(work.cards.lock().expect("cards").is_empty());
}

#[tokio::test]
async fn approve_starts_the_producer_wave() {
    let (studio, work, _) = studio(false);
    let created =
        CreateInitiativeHandler::new(&studio).handle(create_query()).await.expect("create");
    let running = ApproveInitiativeContractHandler::new(&studio)
        .handle(created.id().as_str())
        .await
        .expect("approve");
    assert_eq!(running.status(), InitiativeStatus::Running);
    assert_eq!(work.cards.lock().expect("cards").len(), 3);
    let producer = running.children().iter().find(|child| child.producer()).expect("producer");
    assert_eq!(producer.status(), ChildCardStatus::Implementing);
    let consumer = running
        .children()
        .iter()
        .find(|child| child.project_id() == "sansys-pay")
        .expect("consumer");
    assert_eq!(consumer.status(), ChildCardStatus::Waiting);
}

#[tokio::test]
async fn request_changes_returns_to_approval() {
    let (studio, _, _) = studio(false);
    let created =
        CreateInitiativeHandler::new(&studio).handle(create_query()).await.expect("create");
    let next = RequestInitiativeChangesHandler::new(&studio)
        .handle(RequestInitiativeChangesQuery {
            id: created.id().as_str().to_owned(),
            feedback: "Add the 201 response".into(),
        })
        .await
        .expect("changes");
    assert_eq!(next.status(), InitiativeStatus::AwaitingContractApproval);
}

#[tokio::test]
async fn stop_keeps_worktrees() {
    let (studio, work, _) = studio(false);
    let created =
        CreateInitiativeHandler::new(&studio).handle(create_query()).await.expect("create");
    ApproveInitiativeContractHandler::new(&studio)
        .handle(created.id().as_str())
        .await
        .expect("approve");
    let stopped =
        StopInitiativeHandler::new(&studio).handle(created.id().as_str()).await.expect("stop");
    assert_eq!(stopped.status(), InitiativeStatus::Stopped);
    assert!(work.removed.lock().expect("removed").is_empty());
}

#[tokio::test]
async fn cancel_needs_confirmation_and_rolls_back() {
    let (studio, work, changeset) = studio(true);
    let created =
        CreateInitiativeHandler::new(&studio).handle(create_query()).await.expect("create");
    ApproveInitiativeContractHandler::new(&studio)
        .handle(created.id().as_str())
        .await
        .expect("approve");
    let refused = CancelInitiativeHandler::new(&studio)
        .handle(CancelInitiativeQuery { id: created.id().as_str().to_owned(), confirmed: false })
        .await;
    assert!(refused.is_err());
    let canceled = CancelInitiativeHandler::new(&studio)
        .handle(CancelInitiativeQuery { id: created.id().as_str().to_owned(), confirmed: true })
        .await
        .expect("cancel");
    assert_eq!(canceled.status(), InitiativeStatus::Canceled);
    assert!(!work.removed.lock().expect("removed").is_empty());
    let _ = changeset;
    let _ = (ChangesetEntry::new(1, "x", "y", None), LinkedChangeset::empty());
}
