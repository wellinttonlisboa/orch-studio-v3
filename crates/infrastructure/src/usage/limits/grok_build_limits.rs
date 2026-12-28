//! Limits of Grok Build, by the account that its CLI is signed in to.

use domain::{LimitWindow, LimitWindowKind, PlanLimitsState};
use serde_json::{Value, json};
use tracing::warn;

use super::told_limits::ToldLimits;
use crate::usage::account::{AccountError, GrokBuildAccount};

const MINUTE_MS: u64 = 60 * 1_000;

pub(super) async fn read(account: &GrokBuildAccount) -> ToldLimits {
    let usage = match account.ask("GetCurrentPeriodUsage", &json!({})).await {
        Ok(usage) => usage,
        Err(AccountError::SignedOut) => {
            return ToldLimits::without_plan(PlanLimitsState::SignedOut);
        }
        Err(error) => {
            warn!(%error, "the limits of Grok Build did not come");
            return ToldLimits::without_plan(PlanLimitsState::Failed);
        }
    };
    // The limits say enough without the name of the plan.
    let plan = account.ask("GetPlanInfo", &json!({})).await.ok();
    let plan = plan.and_then(|own| Some(own.pointer("/planInfo/planName")?.as_str()?.to_owned()));
    let windows = told(&usage);
    ToldLimits {
        plan: plan.filter(|own| !own.is_empty()),
        state: if windows.is_empty() {
            PlanLimitsState::NotTold
        } else {
            PlanLimitsState::Known(windows)
        },
    }
}

fn told(usage: &Value) -> Vec<LimitWindow> {
    let moment = |name: &str| {
        let own = &usage[name];
        own.as_u64().or_else(|| own.as_str()?.parse().ok()).filter(|own| *own > 0)
    };
    let (began, ends) = (moment("billingCycleStart"), moment("billingCycleEnd"));
    let length = began.zip(ends).and_then(|(began, ends)| ends.checked_sub(began));
    let window = |(name, kind): (&str, LimitWindowKind)| {
        let used = usage["planUsage"][name].as_f64()?;
        Some(LimitWindow {
            kind,
            used_percent: used.clamp(0.0, 100.0),
            resets_at_unix_ms: ends,
            length_minutes: length.and_then(|own| u32::try_from(own / MINUTE_MS).ok()),
        })
    };
    [
        ("totalPercentUsed", LimitWindowKind::Cycle),
        ("autoPercentUsed", LimitWindowKind::CycleOfOwnModels),
        ("apiPercentUsed", LimitWindowKind::CycleOfOtherModels),
    ]
    .into_iter()
    .filter_map(window)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_part_of_the_month_is_a_window() {
        let windows = told(&json!({
            "billingCycleStart": "1000", "billingCycleEnd": "2592001000",
            "planUsage": { "totalPercentUsed": 46.4, "apiPercentUsed": 120 },
        }));
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[0].kind, LimitWindowKind::Cycle);
        assert_eq!(windows[0].length_minutes, Some(30 * 24 * 60));
        assert_eq!(windows[0].resets_at_unix_ms, Some(2_592_001_000));
        assert!((windows[1].used_percent - 100.0).abs() < f64::EPSILON);
        assert!(told(&json!({ "enabled": false })).is_empty());
    }
}
