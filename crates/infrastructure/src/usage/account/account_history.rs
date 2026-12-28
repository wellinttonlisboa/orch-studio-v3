//! [`AccountHistory`].

use std::sync::{Arc, Mutex, PoisonError};

use application::shared::ports::{Clock, PortError};
use application::usage::ports::{AccountReading, AccountReadingState};
use serde_json::json;
use sha2::{Digest, Sha256};
use tracing::warn;

use super::account_event::{AccountEvent, whole};
use super::account_store::{AccountPart, keep, last};
use super::conversation_folders::ConversationFolders;
use super::grok_build_account::{AccountError, GrokBuildAccount, PROVIDER};
use crate::shared::database::Database;

const HOUR_MS: u64 = 60 * 60 * 1_000;
/// The longest period of the screen.
const EVERYTHING_MS: u64 = 91 * 24 * HOUR_MS;
/// The account may count late.
const AGAIN_MS: u64 = 24 * HOUR_MS;
/// Another service answers each time.
const RECENT_MS: u64 = 5 * 60 * 1_000;
/// What is taken of the account. Another word here reads everything again.
const TAKEN: &str = "cli";
const PAGE: usize = 1_000;
/// Nobody asks for so much in three months: something else is wrong.
const MOST_PAGES: usize = 300;

/// Reads what the account of Grok Build counted for its CLI. Of each request only the moment, the model, the
/// tokens and the cost are taken.
#[derive(Clone)]
pub struct AccountHistory {
    database: Database,
    account: GrokBuildAccount,
    folders: ConversationFolders,
    clock: Arc<dyn Clock>,
    /// How the last reading ended, and when it began.
    ended: Arc<Mutex<Option<(u64, AccountReadingState)>>>,
}

impl AccountHistory {
    /// Reads from the account to the database.
    #[must_use]
    pub fn new(
        database: Database,
        account: GrokBuildAccount,
        folders: ConversationFolders,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self { database, account, folders, clock, ended: Arc::default() }
    }

    fn ended(&self) -> Option<(u64, AccountReadingState)> {
        *self.ended.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Reads what is new, unless it was read some minutes ago.
    pub(crate) async fn read(&self, fresh: bool) {
        let now = self.clock.unix_millis();
        let is_recent = self.ended().is_some_and(|(at, _)| now.saturating_sub(at) < RECENT_MS);
        if (is_recent && !fresh) || self.account.program().await.is_none() {
            return;
        }
        let state = match self.read_from(now).await {
            Ok(()) => AccountReadingState::Read,
            Err(AccountError::SignedOut) => AccountReadingState::SignedOut,
            Err(error) => {
                warn!(%error, "the account of Grok Build was not read");
                AccountReadingState::Failed
            }
        };
        *self.ended.lock().unwrap_or_else(PoisonError::into_inner) = Some((now, state));
    }

    async fn read_from(&self, now: u64) -> Result<(), AccountError> {
        let kept = |error: PortError| AccountError::Failed(error.to_string());
        let person = self.account.ask("GetMe", &json!({})).await?;
        let person = whole(&person["userId"]).ok_or_else(|| missing("GetMe"))?;
        let account = format!("{:x}", Sha256::digest(format!("{TAKEN}:{person}")));
        let last = self.database.run(|conn| last(conn, PROVIDER)).await.map_err(kept)?;
        let from = last
            .filter(|(_, own)| *own == account)
            .map_or(0, |(at, _)| at.saturating_sub(AGAIN_MS))
            .max(now.saturating_sub(EVERYTHING_MS));

        let teams = self.account.ask("GetTeams", &json!({})).await?;
        let teams = teams["teams"].as_array().into_iter().flatten();
        let mut events = self.events(from, now, None).await?;
        for team in teams.filter_map(|own| whole(&own["id"])) {
            events.extend(self.events(from, now, Some((team, person))).await?);
        }
        let folders = self.folders.clone();
        let folders = tokio::task::spawn_blocking(move || folders.read()).await;
        let part = AccountPart {
            account,
            from_unix_ms: i64::try_from(from).unwrap_or(i64::MAX),
            read_at_unix_ms: now,
            events,
            folders: folders.unwrap_or_default(),
        };
        self.database.run(move |conn| keep(conn, PROVIDER, &part)).await.map_err(kept)
    }

    /// The requests of the person alone, or the ones that they made in a team.
    async fn events(
        &self,
        from: u64,
        until: u64,
        team: Option<(u64, u64)>,
    ) -> Result<Vec<AccountEvent>, AccountError> {
        const QUESTION: &str = "GetFilteredUsageEvents";
        let (mut events, mut seen) = (Vec::new(), 0);
        for page in 1..=MOST_PAGES {
            let mut asked = json!({
                "page": page, "pageSize": PAGE,
                "startDate": from.to_string(), "endDate": until.to_string(),
            });
            if let Some((team, person)) = team {
                asked["teamId"] = json!(team);
                asked["userId"] = json!(person);
            }
            let answer = self.account.ask(QUESTION, &asked).await?;
            let answer = answer.as_object().ok_or_else(|| missing(QUESTION))?;
            // An empty list is left out of the answer.
            let found = match answer.get("usageEventsDisplay") {
                Some(own) => own.as_array().ok_or_else(|| missing(QUESTION))?.as_slice(),
                None => &[],
            };
            let is_in = |own: &AccountEvent| {
                u64::try_from(own.at_unix_ms).is_ok_and(|at| (from..=until).contains(&at))
            };
            events.extend(found.iter().filter_map(AccountEvent::read).filter(is_in));
            seen += found.len() as u64;
            let everything = answer.get("totalUsageEventsCount").and_then(whole);
            if found.is_empty() || (found.len() < PAGE && everything.is_none_or(|own| seen >= own))
            {
                return Ok(events);
            }
        }
        Err(AccountError::Failed(format!("{QUESTION}: too many pages")))
    }

    /// How the reading is. None when the CLI is not installed.
    pub(crate) async fn status(&self) -> Result<Option<AccountReading>, PortError> {
        if self.account.program().await.is_none() {
            return Ok(None);
        }
        let last = self.database.run(|conn| last(conn, PROVIDER)).await?;
        Ok(Some(AccountReading {
            provider: PROVIDER.to_owned(),
            state: self.ended().map_or(AccountReadingState::Read, |(_, state)| state),
            read_at_unix_ms: last.map(|(at, _)| at),
        }))
    }

    /// Nothing was read anymore.
    pub(crate) fn forget(&self) {
        *self.ended.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }
}

fn missing(question: &str) -> AccountError {
    AccountError::Failed(format!("{question}: the answer has another shape"))
}
