use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;
use domain::{
    AgentCapabilities, AgentCapabilityProfile, AgentDistribution, AgentKind, AgentKindSlug,
    AgentRunId, AgentRunOwner, AgentRunSnapshot, AgentRunSnapshotParams, AgentRunStatus,
    AgentSessionId, AgentUpdate, AgentUpdateCommand, AgentUpdateFailure, AgentUpdateState,
    DetectedAgent, DisplayName, InstalledAgentsSnapshot, LatestVersionSource, Project, ProjectId,
    ProjectPath, VersionStanding,
};

use super::{
    AgentStanding, AskAgentUpdateHandler, GetAgentUpdatesHandler, GiveUpAgentUpdateHandler,
    RunAgentUpdatesHandler,
};
use crate::agent::ports::{
    AgentHookInstaller, AgentProvider, AgentRegistry, AgentRuleSynchronizer, InstalledAgentsStore,
};
use crate::agent_run::ports::AgentRunRegistry;
use crate::agent_update::AgentUpdatePorts;
use crate::agent_update::ports::{
    AgentReleases, AgentUpdateDesk, AgentUpdateRunner, KnownRelease, ReleaseQuestion,
};
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

const NEWEST: &str = "0.166.0";

struct Codex(AgentKind);

#[async_trait]
impl AgentProvider for Codex {
    fn kind(&self) -> &AgentKind {
        &self.0
    }
    fn declared_capabilities(&self) -> AgentCapabilities {
        AgentCapabilities::HEADLESS
    }
    fn distribution(&self) -> Option<AgentDistribution> {
        Some(AgentDistribution {
            npm_package: Some("@openai/codex"),
            by_hand: Some("codex update"),
            ..AgentDistribution::default()
        })
    }
    async fn detect(&self) -> Result<DetectedAgent, PortError> {
        Err(PortError::Agent("not asked here".to_owned()))
    }
}

/// A computer with only Codex.
struct World {
    providers: Vec<Box<dyn AgentProvider>>,
    path: &'static str,
    version: Mutex<&'static str>,
    at_work: AtomicBool,
    /// What the command leaves installed, or why it fails.
    leaves: Result<&'static str, AgentUpdateFailure>,
    commands: Mutex<Vec<String>>,
    line: Mutex<Vec<(String, AgentUpdate)>>,
}

impl World {
    fn new(path: &'static str, leaves: Result<&'static str, AgentUpdateFailure>) -> Self {
        let slug = AgentKindSlug::new("codex_cli").expect("slug");
        Self {
            providers: vec![Box::new(Codex(AgentKind::new(slug, "Codex", 1).expect("kind")))],
            path,
            version: Mutex::new("codex-cli 0.165.0"),
            at_work: AtomicBool::new(false),
            leaves,
            commands: Mutex::default(),
            line: Mutex::default(),
        }
    }

    fn npm(leaves: Result<&'static str, AgentUpdateFailure>) -> Self {
        Self::new("/usr/local/lib/node_modules/@openai/codex/bin/codex.js", leaves)
    }

    fn ports(&self) -> AgentUpdatePorts<'_> {
        AgentUpdatePorts {
            registry: self,
            installed: self,
            releases: self,
            desk: self,
            runner: self,
            projects: self,
            runs: self,
        }
    }

    async fn standing(&self) -> AgentStanding {
        let told = GetAgentUpdatesHandler::new(self.ports()).handle(false).await.expect("told");
        assert_eq!(told.checked_at_unix_ms, Some(7));
        told.agents.into_iter().next().expect("codex")
    }

    async fn ask(&self) -> Result<(), PortError> {
        AskAgentUpdateHandler::new(self.ports()).handle("codex_cli").await
    }

    async fn run(&self) {
        RunAgentUpdatesHandler::new(self.ports()).handle().await.expect("run");
    }
}

impl AgentRegistry for World {
    fn providers(&self) -> &[Box<dyn AgentProvider>] {
        &self.providers
    }
    fn rule_synchronizers(&self) -> &[Box<dyn AgentRuleSynchronizer>] {
        &[]
    }
    fn hook_installers(&self) -> &[Box<dyn AgentHookInstaller>] {
        &[]
    }
}

#[async_trait]
impl InstalledAgentsStore for World {
    async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        let version = (*self.version.lock().expect("version")).to_owned();
        let profile = AgentCapabilityProfile::declared_fallback(AgentCapabilities::HEADLESS);
        let kind = self.providers[0].kind().clone();
        let path = Some(self.path.to_owned());
        let agent = DetectedAgent::new(kind, true, path, Some(version), profile);
        Ok(InstalledAgentsSnapshot::new(String::new(), vec![agent]))
    }
    async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        self.list_installed().await
    }
}

#[async_trait]
impl AgentReleases for World {
    async fn latest(&self, questions: &[ReleaseQuestion], _: bool) -> Vec<KnownRelease> {
        for question in questions {
            assert_eq!(question.source, LatestVersionSource::Npm("@openai/codex"));
        }
        let answer = KnownRelease { version: Some(NEWEST.to_owned()), asked_at_unix_ms: 7 };
        vec![answer; questions.len()]
    }
}

#[async_trait]
impl AgentUpdateRunner for World {
    async fn run(
        &self,
        command: &AgentUpdateCommand,
        tell: &(dyn Fn(String) + Send + Sync),
    ) -> Result<(), AgentUpdateFailure> {
        let update = AgentUpdateDesk::get(self, "codex_cli").expect("update");
        assert_eq!(*update.state(), AgentUpdateState::Running);
        let refused = GiveUpAgentUpdateHandler::new(self).handle("codex_cli").expect_err("begun");
        assert_eq!(refused.message().0, "agent_update.already_running");
        self.commands.lock().expect("commands").push(command.to_string());
        tell("working".to_owned());
        *self.version.lock().expect("version") = self.leaves.clone()?;
        Ok(())
    }
}

impl AgentUpdateDesk for World {
    fn all(&self) -> Vec<(String, AgentUpdate)> {
        self.line.lock().expect("line").clone()
    }
    fn get(&self, kind: &str) -> Option<AgentUpdate> {
        self.all().into_iter().find(|(own, _)| own == kind).map(|(_, own)| own)
    }
    fn put(&self, kind: &str, update: AgentUpdate) {
        *self.line.lock().expect("line") = vec![(kind.to_owned(), update)];
    }
    fn remove(&self, _: &str) {
        self.line.lock().expect("line").clear();
    }
    fn write(&self, _: &str, text: String) {
        self.line.lock().expect("line")[0].1.write(text);
    }
}

#[async_trait]
impl ProjectRepository for World {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(vec![
            Project::with_default_catalog(
                ProjectId::new("demo").expect("id"),
                DisplayName::new("Demo").expect("name"),
                ProjectPath::new("/demo").expect("path"),
            )
            .expect("project"),
        ])
    }
    async fn find_by_id(&self, _: &ProjectId) -> Result<Option<Project>, PortError> {
        Ok(None)
    }
    async fn save(&self, _: &Project) -> Result<(), PortError> {
        Ok(())
    }
    async fn remove(&self, _: &ProjectId) -> Result<(), PortError> {
        Ok(())
    }
}

#[async_trait]
impl AgentRunRegistry for World {
    async fn active(
        &self,
        _: &ProjectId,
        _: &AgentRunOwner,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        Ok(None)
    }
    async fn get(
        &self,
        _: &ProjectId,
        _: &AgentRunId,
    ) -> Result<Option<AgentRunSnapshot>, PortError> {
        Ok(None)
    }
    async fn upsert(&self, _: &ProjectId, _: AgentRunSnapshot) -> Result<(), PortError> {
        Ok(())
    }
    async fn list_for_project(&self, _: &ProjectId) -> Result<Vec<AgentRunSnapshot>, PortError> {
        let status = if self.at_work.load(Ordering::Relaxed) {
            AgentRunStatus::Running
        } else {
            AgentRunStatus::Completed
        };
        Ok(vec![AgentRunSnapshot::from_params(AgentRunSnapshotParams {
            id: AgentRunId::new("run").expect("id"),
            owner: AgentRunOwner::Conversation(AgentSessionId::new("talk").expect("id")),
            stage: None,
            provider_slug: "codex_cli".to_owned(),
            status,
            takes_answers: true,
            started_at_unix_ms: 1,
            finished_at_unix_ms: None,
        })])
    }
}

#[tokio::test]
async fn an_update_waits_for_who_works_and_then_brings_the_new_version() {
    let world = World::npm(Ok("codex-cli 0.166.0"));
    let own = world.standing().await;
    assert_eq!((own.installed.as_deref(), own.latest.as_deref()), (Some("0.165.0"), Some(NEWEST)));
    assert_eq!((own.standing, own.installer), (VersionStanding::Outdated, "npm"));

    world.at_work.store(true, Ordering::Relaxed);
    world.ask().await.expect("asked");
    world.run().await;
    let own = world.standing().await;
    assert_eq!((own.at_work, own.update), (1, Some(AgentUpdate::asked())));
    assert!(world.commands.lock().expect("commands").is_empty());

    world.at_work.store(false, Ordering::Relaxed);
    world.run().await;
    let own = world.standing().await;
    assert_eq!((own.standing, own.update), (VersionStanding::UpToDate, None));
    let commands = world.commands.lock().expect("commands").clone();
    assert_eq!(commands, ["npm install --global --prefix /usr/local @openai/codex@latest"]);
}

#[tokio::test]
async fn one_that_does_not_work_says_why_and_can_be_asked_again() {
    for (leaves, why) in [
        (Err(AgentUpdateFailure::Exited(1)), AgentUpdateFailure::Exited(1)),
        (Ok("codex-cli 0.165.0"), AgentUpdateFailure::Unchanged),
    ] {
        let world = World::npm(leaves);
        world.ask().await.expect("asked");
        world.run().await;
        world.run().await;
        assert_eq!(world.commands.lock().expect("commands").len(), 1);
        let update = world.standing().await.update.expect("update");
        assert_eq!(*update.state(), AgentUpdateState::Failed(why));
        assert_eq!(update.output(), ["working"]);
        world.ask().await.expect("again");
        assert_eq!(world.standing().await.update, Some(AgentUpdate::asked()));
        GiveUpAgentUpdateHandler::new(&world).handle("codex_cli").expect("gave up");
        assert_eq!(world.standing().await.update, None);
    }
}

#[tokio::test]
async fn an_unknown_installation_only_gives_the_command() {
    let world = World::new("/usr/bin/codex", Ok("codex-cli 0.166.0"));
    let own = world.standing().await;
    assert_eq!((own.command.as_deref(), own.updates_here), (Some("codex update"), false));
    let refused = world.ask().await.expect_err("by hand");
    assert_eq!(refused.message().0, "agent_update.only_by_hand");
    let handler = AskAgentUpdateHandler::new(world.ports());
    let missing = handler.handle("kiro").await.expect_err("missing");
    assert_eq!(missing.message().0, "agent.not_installed");
}
