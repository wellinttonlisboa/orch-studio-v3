//! Recognizes that the plan of the person ran out.

use domain::UsageLimit;

/// Words of the CLIs for a plan or a quota that ended. A limit per minute is not one: it passes by
/// itself and the CLI tries again.
const WORDS: [&str; 5] = [
    "usage limit",
    "hit your limit",
    "limit reached",
    "exceeded your current quota",
    "exhausted your daily quota",
];

/// The limit told by a message, with the time when it comes as `|<seconds>`.
pub(super) fn usage_limit(message: &str) -> Option<UsageLimit> {
    let lower = message.to_lowercase();
    if !WORDS.iter().any(|words| lower.contains(words)) {
        return None;
    }
    let seconds = message.rsplit_once('|').and_then(|(_, time)| time.trim().parse::<u64>().ok());
    Some(UsageLimit { resets_at_unix_ms: seconds.map(|own| own.saturating_mul(1_000)) })
}

#[cfg(test)]
mod tests {
    use super::usage_limit;

    #[test]
    fn a_plan_that_ended_is_told_apart_from_other_failures() {
        let limit = usage_limit("Claude AI usage limit reached|1767225600").expect("limit");
        assert_eq!(limit.resets_at_unix_ms, Some(1_767_225_600_000));
        let limit = usage_limit("You've hit your usage limit. Try again later.").expect("limit");
        assert_eq!(limit.resets_at_unix_ms, None);
        assert_eq!(usage_limit("429: too many requests, retrying"), None);
    }
}
