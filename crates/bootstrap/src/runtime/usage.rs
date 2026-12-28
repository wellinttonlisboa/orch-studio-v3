//! What the agents consumed, and what is left of the plans.

use super::Runtime;
use super::agents::AgentPorts;
use super::foundation::Foundation;
use super::test_doubles::TestDoubles;
use application::shared::ports::PortError;
use application::usage::ports::{
    CliHistory, ModelPrices, PlanLimitsReader, UsageCalendar, UsageLedger,
};
use application::usage::use_cases::UsageReportPorts;
use infrastructure::usage::{
    AccountHistory, BundledPrices, CliPlanLimits, ConversationFolders, GrokBuildAccount,
    HistoryFolders, LocalCliHistory, LocalUsageCalendar, SqliteUsageLedger,
};
use std::sync::Arc;

/// What the agents consumed, and what is left of the plans.
pub(super) struct UsagePorts {
    ledger: Arc<dyn UsageLedger>,
    history: Arc<dyn CliHistory>,
    prices: Arc<dyn ModelPrices>,
    calendar: Arc<dyn UsageCalendar>,
    limits: Arc<dyn PlanLimitsReader>,
}

impl UsagePorts {
    pub(super) fn wire(
        base: &Foundation,
        agents: &AgentPorts,
        doubles: &TestDoubles,
    ) -> Result<Self, PortError> {
        let folders = if base.isolated {
            HistoryFolders::default()
        } else {
            HistoryFolders::of_this_computer()
        };
        let folders = doubles.history_folders.clone().unwrap_or(folders);
        let clock = Arc::clone(&base.clock);
        let agents = &agents.agent_store;
        let account = (!base.isolated)
            .then(|| GrokBuildAccount::of_this_computer(Arc::clone(agents)))
            .transpose()?;
        let counted = account.clone().map(|own| {
            let folders = ConversationFolders::of_this_computer();
            AccountHistory::new(base.database.clone(), own, folders, Arc::clone(&clock))
        });
        let limits = doubles.plan_limits.clone().unwrap_or_else(|| {
            Arc::new(CliPlanLimits::new(Arc::clone(agents), account, Arc::clone(&clock)))
        });
        Ok(Self {
            ledger: Arc::new(SqliteUsageLedger::new(base.database.clone())),
            history: Arc::new(LocalCliHistory::new(base.database.clone(), folders, counted, clock)),
            prices: Arc::new(BundledPrices::new()?),
            calendar: Arc::new(LocalUsageCalendar),
            limits,
        })
    }
}

impl Runtime {
    /// What the usage report is made of.
    #[must_use]
    pub fn usage_report(&self) -> UsageReportPorts<'_> {
        UsageReportPorts {
            ledger: self.usage.ledger.as_ref(),
            projects: self.project.projects.as_ref(),
            settings: self.settings.usage_privacy.as_ref(),
            history: self.usage.history.as_ref(),
            prices: self.usage.prices.as_ref(),
            calendar: self.usage.calendar.as_ref(),
            clock: self.base.clock.as_ref(),
        }
    }

    /// History of the CLIs on this computer.
    #[must_use]
    pub fn cli_history(&self) -> &dyn CliHistory {
        self.usage.history.as_ref()
    }

    /// Limits of the plans of the CLIs.
    #[must_use]
    pub fn plan_limits(&self) -> &dyn PlanLimitsReader {
        self.usage.limits.as_ref()
    }
}
