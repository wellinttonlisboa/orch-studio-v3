//! [`CliPlanLimits`].

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use application::agent::ports::InstalledAgentsStore;
use application::shared::ports::{Clock, PortError};
use application::usage::ports::PlanLimitsReader;
use async_trait::async_trait;
use domain::{PlanLimits, PlanLimitsState};
use tokio::sync::Mutex;
use tokio::task::JoinSet;
use tracing::warn;

use super::told_limits::ToldLimits;
use super::{claude_code_limits, codex_limits, grok_build_limits};
use crate::usage::account::{GrokBuildAccount, PROVIDER};

/// The limits change slowly, and each question starts a program.
const RECENT_MS: u64 = 2 * 60 * 1_000;
const PATIENCE: Duration = Duration::from_secs(25);

/// Asks the installed CLIs, all at once. Each one uses its own login.
pub struct CliPlanLimits {
    agents: Arc<dyn InstalledAgentsStore>,
    grok_build: Option<GrokBuildAccount>,
    clock: Arc<dyn Clock>,
    /// Held while the CLIs answer, so that two screens ask once.
    last: Mutex<Option<(u64, Vec<PlanLimits>)>>,
}

impl CliPlanLimits {
    /// Asks the CLIs that are installed on this computer. Grok Build does not tell by itself: its
    /// account does.
    #[must_use]
    pub fn new(
        agents: Arc<dyn InstalledAgentsStore>,
        grok_build: Option<GrokBuildAccount>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { agents, grok_build, clock, last: Mutex::new(None) }
    }
}

#[async_trait]
impl PlanLimitsReader for CliPlanLimits {
    async fn read(&self, fresh: bool) -> Result<Vec<PlanLimits>, PortError> {
        let mut last = self.last.lock().await;
        let now = self.clock.unix_millis();
        if let Some((at, limits)) = &*last
            && !fresh
            && now.saturating_sub(*at) < RECENT_MS
        {
            return Ok(limits.clone());
        }
        let mut answers = JoinSet::new();
        for (place, agent) in self.agents.list_installed().await?.agents().iter().enumerate() {
            let Some(program) = agent.executable_path().map(PathBuf::from) else { continue };
            let provider = agent.kind().slug().as_str().to_owned();
            let grok_build = self.grok_build.clone();
            answers.spawn(async move {
                let told = match grok_build.filter(|_| provider == PROVIDER) {
                    Some(account) => grok_build_limits::read(&account).await,
                    None => ask(&provider, program).await,
                };
                (place, provider, told)
            });
        }
        let mut answers = answers.join_all().await;
        answers.sort_by_key(|(place, ..)| *place);
        let limits: Vec<PlanLimits> = answers
            .into_iter()
            .map(|(_, provider, told)| PlanLimits {
                provider,
                plan: told.plan,
                state: told.state,
                checked_at_unix_ms: self.clock.unix_millis(),
            })
            .collect();
        *last = Some((self.clock.unix_millis(), limits.clone()));
        drop(last);
        Ok(limits)
    }
}

async fn ask(provider: &str, program: PathBuf) -> ToldLimits {
    let answer = async {
        match provider {
            "claude_code" => claude_code_limits::read(&program).await,
            "codex_cli" => codex_limits::read(&program).await,
            _ => Ok(ToldLimits::without_plan(PlanLimitsState::NotTold)),
        }
    };
    let too_long = |_| Err(PortError::Io("it took too long".to_owned()));
    let told = tokio::time::timeout(PATIENCE, answer).await.unwrap_or_else(too_long);
    told.unwrap_or_else(|error| {
        warn!(%error, provider, "the limits of a plan did not come");
        ToldLimits::without_plan(PlanLimitsState::Failed)
    })
}
