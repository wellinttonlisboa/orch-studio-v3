//! Limits of Codex, by its app server.

use std::path::Path;

use application::shared::ports::PortError;
use domain::{LimitWindow, PlanLimitsState};
use serde_json::{Value, json};

use super::question_channel::QuestionChannel;
use super::told_limits::{ToldLimits, window};

pub(super) async fn read(program: &Path) -> Result<ToldLimits, PortError> {
    let mut channel = QuestionChannel::open(program, &["app-server"])?;
    let client = json!({ "name": "code_studio", "version": env!("CARGO_PKG_VERSION") });
    ask(&mut channel, 1, "initialize", &json!({ "clientInfo": client })).await?;
    channel.tell(&json!({ "method": "initialized" })).await?;
    let account = ask(&mut channel, 2, "account/read", &json!({})).await?;
    match account.pointer("/account/type").and_then(Value::as_str) {
        Some("apiKey") => return Ok(ToldLimits::without_plan(PlanLimitsState::PaysByUse)),
        None if account["requiresOpenaiAuth"] == true => {
            return Ok(ToldLimits::without_plan(PlanLimitsState::SignedOut));
        }
        // Another server of models, without a plan.
        None => return Ok(ToldLimits::without_plan(PlanLimitsState::NotTold)),
        Some(_) => {}
    }
    told(&ask(&mut channel, 3, "account/rateLimits/read", &Value::Null).await?)
}

/// The answer, or null when the server refuses.
async fn ask(
    channel: &mut QuestionChannel,
    id: u32,
    method: &str,
    params: &Value,
) -> Result<Value, PortError> {
    let question = json!({ "id": id, "method": method, "params": params });
    channel.ask(&question, |line| (line["id"] == id).then(|| line["result"].take())).await
}

fn told(answer: &Value) -> Result<ToldLimits, PortError> {
    let main = &answer["rateLimits"];
    if !main.is_object() {
        return Err(PortError::Io("the limits of Codex did not come".to_owned()));
    }
    let mut windows = windows_of(main, None);
    let others = answer["rateLimitsByLimitId"].as_object().into_iter().flat_map(|own| own.values());
    for other in others.filter(|other| other["limitId"] != main["limitId"]) {
        let name = other["limitName"].as_str().map(str::to_owned);
        windows.extend(name.map(|own| windows_of(other, Some(own))).into_iter().flatten().filter(
            // The session of a model would look as the one of the plan.
            |own| matches!(own.kind, domain::LimitWindowKind::WeekOfModel(_)),
        ));
    }
    let plan = main["planType"].as_str().map(str::to_owned);
    Ok(ToldLimits { plan, state: PlanLimitsState::Known(windows) })
}

fn windows_of(limits: &Value, model: Option<String>) -> Vec<LimitWindow> {
    ["primary", "secondary"]
        .into_iter()
        .filter_map(|name| {
            let told = &limits[name];
            let minutes = u32::try_from(told["windowDurationMins"].as_u64()?).ok()?;
            let resets_at = told["resetsAt"].as_u64().map(|own| own.saturating_mul(1_000));
            Some(window(minutes, model.clone(), told["usedPercent"].as_f64()?, resets_at))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use domain::LimitWindowKind;

    use super::*;

    #[test]
    fn windows_come_with_their_length() {
        let limits = |id: &str, name: Value, percent: u32| {
            json!({
                "limitId": id, "limitName": name, "planType": "plus",
                "primary": { "usedPercent": percent, "windowDurationMins": 300, "resetsAt": 1_798_390_800 },
                "secondary": { "usedPercent": 34, "windowDurationMins": 10_080, "resetsAt": null },
            })
        };
        let answer = json!({
            "rateLimits": limits("codex", Value::Null, 12),
            "rateLimitsByLimitId": {
                "codex": limits("codex", Value::Null, 12), "other": limits("other", json!("Spark"), 5),
            },
        });
        let told = told(&answer).expect("told");
        let PlanLimitsState::Known(windows) = told.state else { panic!("known") };
        assert_eq!(told.plan.as_deref(), Some("plus"));
        let kinds: Vec<_> = windows.iter().map(|own| own.kind.clone()).collect();
        let of_model = LimitWindowKind::WeekOfModel("Spark".to_owned());
        assert_eq!(kinds, [LimitWindowKind::Session, LimitWindowKind::Week, of_model]);
        assert_eq!(windows[0].resets_at_unix_ms, Some(1_798_390_800_000));
        assert!(super::told(&Value::Null).is_err());
    }
}
