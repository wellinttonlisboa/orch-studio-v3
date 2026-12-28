//! [`GetUsageReportHandler`].

use std::path::Path;

use std::collections::BTreeSet;

use domain::{CliHistoryPermission, Project, ProjectId, UsagePeriod, UsageReport};

use crate::project::ports::ProjectRepository;
use crate::settings::ports::UsagePrivacySettingsRepository;
use crate::shared::ports::{Clock, PortError};
use crate::usage::ports::{
    CliHistory, CliHistoryStatus, ModelPrices, UsageCalendar, UsageLedger, WorkFolder,
};

/// A screen asks again while the history is read: that must not begin another reading.
const RECENT_MS: u64 = 30 * 1_000;

/// Which consumption to sum.
#[derive(Debug, Clone)]
pub struct GetUsageReportQuery {
    /// How far back.
    pub period: UsagePeriod,
    /// None for all of them.
    pub project_id: Option<ProjectId>,
    /// Slugs of the CLIs to count. Empty for all of them.
    pub providers: Vec<String>,
    /// Whether what was read some minutes ago is not enough.
    pub fresh: bool,
}

/// What was consumed, and how complete the numbers are.
#[derive(Debug, Clone)]
pub struct GetUsageReportOutput {
    /// The sums.
    pub report: UsageReport,
    /// Slugs of every CLI with something in the period, also of the ones that were left out.
    pub providers: Vec<String>,
    /// Known projects, for their names.
    pub projects: Vec<Project>,
    /// Day of the prices of the estimate.
    pub prices_taken_on: String,
    /// Whether the history of the CLIs may be read.
    pub history: CliHistoryPermission,
    /// How its reading is.
    pub history_status: CliHistoryStatus,
}

/// What the report is made of.
#[derive(Clone, Copy)]
pub struct UsageReportPorts<'a> {
    /// What was consumed.
    pub ledger: &'a dyn UsageLedger,
    /// Projects of this computer.
    pub projects: &'a dyn ProjectRepository,
    /// The answer about the history.
    pub settings: &'a dyn UsagePrivacySettingsRepository,
    /// History of the CLIs.
    pub history: &'a dyn CliHistory,
    /// Prices of the models.
    pub prices: &'a dyn ModelPrices,
    /// Days of this computer.
    pub calendar: &'a dyn UsageCalendar,
    /// The moment of now.
    pub clock: &'a dyn Clock,
}

/// Sums what the agents consumed in a period.
pub struct GetUsageReportHandler<'a> {
    ports: UsageReportPorts<'a>,
}

impl<'a> GetUsageReportHandler<'a> {
    /// Creates the handler.
    pub const fn new(ports: UsageReportPorts<'a>) -> Self {
        Self { ports }
    }

    /// Runs the use case.
    pub async fn handle(
        &self,
        query: GetUsageReportQuery,
    ) -> Result<GetUsageReportOutput, PortError> {
        let ports = &self.ports;
        let history = ports.settings.load().await?.cli_history();
        let read_at = ports.history.status().await?.read_at_unix_ms;
        let now = ports.clock.unix_millis();
        let is_recent = read_at.is_some_and(|at| now.saturating_sub(at) < RECENT_MS);
        if history == CliHistoryPermission::Allowed && (query.fresh || !is_recent) {
            // The numbers of now are answered; what is new comes in the next report.
            ports.history.read_news(query.fresh);
        }
        let projects = ports.projects.list().await?;
        let starts = ports.calendar.starts(query.period, now);
        let mut records = Vec::new();
        let mut providers = BTreeSet::new();
        for entry in ports.ledger.since(starts.first().copied().unwrap_or_default()).await? {
            let mut record = entry.record;
            if let (None, Some(folder)) = (&record.project_id, &entry.folder) {
                record.project_id = owner_of(folder, &projects);
            }
            if query.project_id.is_none() || record.project_id == query.project_id {
                let is_counted =
                    query.providers.is_empty() || query.providers.contains(&record.provider);
                providers.insert(record.provider.clone());
                if is_counted {
                    records.push(record);
                }
            }
        }
        let price_of = |model: &str| ports.prices.price_of(model);
        Ok(GetUsageReportOutput {
            report: UsageReport::new(&records, &starts, price_of),
            providers: providers.into_iter().collect(),
            projects,
            prices_taken_on: ports.prices.taken_on().to_owned(),
            history,
            history_status: ports.history.status().await?,
        })
    }
}

/// The project that has a folder. Of one inside another, the inner one.
fn owner_of(folder: &WorkFolder, projects: &[Project]) -> Option<ProjectId> {
    let has = |project: &&Project| folder.is_in(project.path().as_str());
    let depth = |project: &&Project| Path::new(project.path().as_str()).components().count();
    projects.iter().filter(has).max_by_key(depth).map(|project| project.id().clone())
}
