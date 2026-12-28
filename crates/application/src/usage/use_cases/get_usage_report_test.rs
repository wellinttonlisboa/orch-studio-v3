use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use async_trait::async_trait;
use domain::{
    CliHistoryPermission, DisplayName, ModelPrice, Project, ProjectId, ProjectPath, TokenCounts,
    UsagePeriod, UsagePrivacySettings, UsageRecord, UsageWork,
};

use super::{
    AnswerCliHistoryCommand, AnswerCliHistoryHandler, GetUsageReportHandler, GetUsageReportOutput,
    GetUsageReportQuery, UsageReportPorts,
};
use crate::project::ports::ProjectRepository;
use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::{Clock, PortError};
use crate::usage::ports::{
    CliHistory, CliHistoryStatus, LedgerEntry, ModelPrices, UsageCalendar, UsageLedger, WorkFolder,
};

/// Everything around the use cases.
struct World {
    projects: Vec<Project>,
    entries: Vec<LedgerEntry>,
    settings: Mutex<UsagePrivacySettings>,
    readings: AtomicU32,
    erasings: AtomicU32,
    read_at: AtomicU64,
}

#[async_trait]
impl UsageLedger for World {
    async fn since(&self, _: u64) -> Result<Vec<LedgerEntry>, PortError> {
        Ok(self.entries.clone())
    }
}

#[async_trait]
impl ProjectRepository for World {
    async fn list(&self) -> Result<Vec<Project>, PortError> {
        Ok(self.projects.clone())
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
impl UsagePrivacySettingsRepository for World {
    async fn load(&self) -> Result<UsagePrivacySettings, PortError> {
        Ok(self.settings.lock().expect("settings").clone())
    }
    async fn save(&self, settings: &UsagePrivacySettings) -> Result<(), PortError> {
        *self.settings.lock().expect("settings") = settings.clone();
        Ok(())
    }
}

#[async_trait]
impl CliHistory for World {
    fn read_news(&self, _: bool) {
        self.readings.fetch_add(1, Ordering::Relaxed);
    }
    async fn status(&self) -> Result<CliHistoryStatus, PortError> {
        let read_at = self.read_at.load(Ordering::Relaxed);
        let read_at_unix_ms = (read_at > 0).then_some(read_at);
        Ok(CliHistoryStatus { read_at_unix_ms, ..CliHistoryStatus::default() })
    }
    async fn forget(&self) -> Result<(), PortError> {
        // Nothing may read again from here on.
        assert_eq!(
            self.settings.lock().expect("settings").cli_history(),
            CliHistoryPermission::Refused
        );
        self.erasings.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

impl ModelPrices for World {
    fn price_of(&self, _: &str) -> Option<ModelPrice> {
        None
    }
    fn taken_on(&self) -> &'static str {
        "2026-01-01"
    }
}

impl UsageCalendar for World {
    fn starts(&self, _: UsagePeriod, _: u64) -> Vec<u64> {
        vec![0]
    }
}

impl Clock for World {
    fn now_rfc3339(&self) -> String {
        String::new()
    }
    fn unix_millis(&self) -> u64 {
        100_000
    }
}

fn outside(folder: &str) -> LedgerEntry {
    LedgerEntry {
        record: UsageRecord {
            at_unix_ms: 1,
            provider: "claude_code".to_owned(),
            model: None,
            project_id: None,
            work: UsageWork::Outside,
            tokens: Some(TokenCounts { input: 1, ..TokenCounts::default() }),
            told_cost_usd: Some(1.0),
            is_final: true,
        },
        folder: Some(WorkFolder::Path(folder.to_owned())),
    }
}

fn world(entries: Vec<LedgerEntry>) -> World {
    let project = |id: &str, path: &str| {
        let name = DisplayName::new(id).expect("name");
        let path = ProjectPath::new(path).expect("path");
        Project::with_default_catalog(ProjectId::new(id).expect("id"), name, path).expect("project")
    };
    World {
        projects: vec![project("shop", "/code/shop"), project("api", "/code/shop/api")],
        entries,
        settings: Mutex::new(UsagePrivacySettings::default_values()),
        readings: AtomicU32::new(0),
        erasings: AtomicU32::new(0),
        read_at: AtomicU64::new(0),
    }
}

async fn report(world: &World, project: Option<&str>) -> GetUsageReportOutput {
    let ports = UsageReportPorts {
        ledger: world,
        projects: world,
        settings: world,
        history: world,
        prices: world,
        calendar: world,
        clock: world,
    };
    let project_id = project.map(|id| ProjectId::new(id).expect("id"));
    let query = GetUsageReportQuery {
        period: UsagePeriod::Days(7),
        project_id,
        providers: Vec::new(),
        fresh: false,
    };
    GetUsageReportHandler::new(ports).handle(query).await.expect("report")
}

#[tokio::test]
async fn work_in_a_folder_belongs_to_the_innermost_project() {
    let folders = ["/code/shop", "/code/shop/web", "/code/shop/api/src", "/code/shopping"];
    let world = world(folders.map(outside).to_vec());
    let all = report(&world, None).await.report;
    let tokens = |id: Option<&str>| {
        let own =
            |row: &&domain::ProjectUsage| row.project_id.as_ref().map(ProjectId::as_str) == id;
        all.projects.iter().find(own).map(|row| row.amount.tokens.total())
    };
    assert_eq!(
        [tokens(Some("shop")), tokens(Some("api")), tokens(None)],
        [Some(2), Some(1), Some(1)]
    );
    assert_eq!(report(&world, Some("api")).await.report.total.tokens.total(), 1);
}

#[tokio::test]
async fn the_history_is_only_read_after_a_yes() {
    let world = world(Vec::new());
    let handler = AnswerCliHistoryHandler::new(&world, &world);
    let answer = |allowed| handler.handle(AnswerCliHistoryCommand { allowed });
    assert_eq!(report(&world, None).await.history, CliHistoryPermission::NotAsked);
    assert_eq!(world.readings.load(Ordering::Relaxed), 0);
    answer(true).await.expect("yes");
    report(&world, None).await;
    assert_eq!(world.readings.load(Ordering::Relaxed), 2);
    // The one of ten seconds ago is enough, the one of a minute ago is not.
    world.read_at.store(90_000, Ordering::Relaxed);
    report(&world, None).await;
    assert_eq!(world.readings.load(Ordering::Relaxed), 2);
    world.read_at.store(40_000, Ordering::Relaxed);
    report(&world, None).await;
    assert_eq!(world.readings.load(Ordering::Relaxed), 3);
    answer(false).await.expect("no");
    assert_eq!(report(&world, None).await.history, CliHistoryPermission::Refused);
    assert_eq!(world.readings.load(Ordering::Relaxed), 3);
    assert_eq!(world.erasings.load(Ordering::Relaxed), 1);
}
