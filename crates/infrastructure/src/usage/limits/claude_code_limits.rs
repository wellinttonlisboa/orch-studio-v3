//! Limits of Claude Code, by the questions of its own programs.

use std::path::Path;

use application::shared::ports::PortError;
use chrono::DateTime;
use domain::{LimitWindow, LimitWindowKind, PlanLimitsState};
use serde_json::{Value, json};

use super::question_channel::QuestionChannel;
use super::told_limits::{ToldLimits, window};

/// It answers without a conversation: nothing is sent to a model, and nothing is kept. Neither
/// tools, hooks, servers nor settings of the person start.
const ARGS: [&str; 14] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
    "--no-session-persistence",
    "--strict-mcp-config",
    "--tools",
    "",
    "--setting-sources",
    "",
    "--settings",
    r#"{"disableAllHooks":true}"#,
];

pub(super) async fn read(program: &Path) -> Result<ToldLimits, PortError> {
    let mut channel = QuestionChannel::open(program, &ARGS)?;
    let account = ask(&mut channel, "initialize").await?;
    let by_key = account.pointer("/account/apiKeySource").is_some_and(Value::is_string);
    if by_key {
        return Ok(ToldLimits::without_plan(PlanLimitsState::PaysByUse));
    }
    if account.pointer("/account/tokenSource").and_then(Value::as_str) == Some("none") {
        return Ok(ToldLimits::without_plan(PlanLimitsState::SignedOut));
    }
    Ok(told(&ask(&mut channel, "get_usage").await?))
}

async fn ask(channel: &mut QuestionChannel, subject: &str) -> Result<Value, PortError> {
    let question = json!({
        "type": "control_request",
        "request_id": subject,
        "request": { "subtype": subject },
    });
    channel
        .ask(&question, |line| {
            let answers = line["type"] == "control_response"
                && line.pointer("/response/request_id").and_then(Value::as_str) == Some(subject);
            // An error has no response inside.
            answers.then(|| line["response"]["response"].take())
        })
        .await
}

fn told(answer: &Value) -> ToldLimits {
    let plan = answer["subscription_type"].as_str().map(str::to_owned);
    let limits = &answer["rate_limits"];
    if answer["rate_limits_available"] != true || !limits.is_object() {
        // A cloud account or a company one has no windows.
        return ToldLimits { plan, state: PlanLimitsState::NotTold };
    }
    let mut windows: Vec<LimitWindow> = [("five_hour", 5 * 60), ("seven_day", 7 * 24 * 60)]
        .into_iter()
        .filter_map(|(name, minutes)| one(&limits[name], minutes, None))
        .collect();
    for scoped in limits["model_scoped"].as_array().into_iter().flatten() {
        let model = scoped["display_name"].as_str().map(str::to_owned);
        windows.extend(model.and_then(|own| one(scoped, 7 * 24 * 60, Some(own))));
    }
    let extra = &limits["extra_usage"];
    if let (true, Some(used)) = (extra["is_enabled"] == true, extra["utilization"].as_f64()) {
        windows.push(LimitWindow {
            kind: LimitWindowKind::Month,
            used_percent: used.clamp(0.0, 100.0),
            resets_at_unix_ms: None,
            length_minutes: None,
        });
    }
    ToldLimits { plan, state: PlanLimitsState::Known(windows) }
}

fn one(told: &Value, minutes: u32, model: Option<String>) -> Option<LimitWindow> {
    let resets_at =
        told["resets_at"].as_str().and_then(|own| DateTime::parse_from_rfc3339(own).ok());
    let resets_at = resets_at.and_then(|own| u64::try_from(own.timestamp_millis()).ok());
    Some(window(minutes, model, told["utilization"].as_f64()?, resets_at))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_come_by_length_and_by_model() {
        let answer = json!({
            "subscription_type": "max", "rate_limits_available": true,
            "rate_limits": {
                "five_hour": { "utilization": 38.0, "resets_at": "2026-12-27T17:00:00+00:00" },
                "seven_day": { "utilization": 71, "resets_at": null },
                "model_scoped": [{ "display_name": "Opus", "utilization": 12.5, "resets_at": null }],
                "extra_usage": { "is_enabled": true, "utilization": 104.0 },
            },
        });
        let ToldLimits { plan, state: PlanLimitsState::Known(windows) } = told(&answer) else {
            panic!("known")
        };
        assert_eq!(plan.as_deref(), Some("max"));
        let kinds: Vec<_> =
            windows.iter().map(|own| (own.kind.clone(), own.used_percent)).collect();
        assert_eq!(
            kinds,
            [
                (LimitWindowKind::Session, 38.0),
                (LimitWindowKind::Week, 71.0),
                (LimitWindowKind::WeekOfModel("Opus".to_owned()), 12.5),
                (LimitWindowKind::Month, 100.0),
            ]
        );
        assert_eq!(windows[0].resets_at_unix_ms, Some(1_798_390_800_000));
        assert_eq!(told(&json!({})).state, PlanLimitsState::NotTold);
    }
}
