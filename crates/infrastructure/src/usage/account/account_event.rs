//! [`AccountEvent`].

use domain::TokenCounts;
use serde_json::Value;

/// How the account names the CLI, which is the only one of its programs that this app runs.
const CLI: &str = "cli";
/// Start of the models of the Grok Bot, for a request that does not tell its program.
const BOT: &str = "grok-bot";

/// All that is taken of a request that the account counted.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct AccountEvent {
    /// Tells it from every other one, when the account gives it a name.
    pub(super) name: Option<String>,
    pub(super) at_unix_ms: i64,
    pub(super) model: String,
    pub(super) conversation: Option<String>,
    /// Whether a program asked, as this app does.
    pub(super) by_program: bool,
    pub(super) tokens: TokenCounts,
    /// What it costs in the API, as the account tells.
    pub(super) cost_usd: Option<f64>,
}

impl AccountEvent {
    /// None for what used no tokens, and for what another program asked: the editor, the Grok Bot
    /// and the agents in the cloud use the same account.
    pub(super) fn read(event: &Value) -> Option<Self> {
        let used = event["tokenUsage"].as_object()?;
        let count = |name: &str| used.get(name).and_then(whole).unwrap_or_default();
        let told = |name: &str| event[name].as_str().filter(|own| !own.is_empty());
        let model = told("model")?;
        let is_untold_but_likely = || {
            !model.starts_with(BOT)
                && told("cloudAgentId").is_none()
                && told("automationId").is_none()
        };
        let is_of_the_cli =
            told("clientType").map_or_else(is_untold_but_likely, |program| program == CLI);
        if !is_of_the_cli {
            return None;
        }
        Some(Self {
            name: told("usageEventId").map(str::to_owned),
            at_unix_ms: whole(&event["timestamp"]).and_then(|own| i64::try_from(own).ok())?,
            model: model.to_owned(),
            conversation: told("conversationId").map(str::to_owned),
            by_program: event["isHeadless"] == true,
            tokens: TokenCounts {
                input: count("inputTokens"),
                cached: count("cacheReadTokens"),
                written: count("cacheWriteTokens"),
                written_long: 0,
                output: count("outputTokens"),
            },
            cost_usd: used.get("totalCents").and_then(Value::as_f64).map(|own| own / 100.0),
        })
    }
}

/// Large numbers come as text.
pub(super) fn whole(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| value.as_str()?.parse().ok())
}
