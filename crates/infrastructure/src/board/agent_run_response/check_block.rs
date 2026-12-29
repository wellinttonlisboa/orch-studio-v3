//! Parses the ```code-check block of a check.

use domain::{CardStage, SpecCheck, SpecCheckItem, SpecCheckLevel, SpecCheckReport};
use serde::Deserialize;

const FENCE_START: &str = "```code-check";

#[derive(Deserialize)]
struct WrittenCheck {
    check: String,
    #[serde(default)]
    summary: String,
    items: Vec<WrittenItem>,
}

#[derive(Deserialize)]
struct WrittenItem {
    #[serde(default)]
    level: String,
    title: String,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    solved_in: Option<String>,
}

/// The last check in the text, since an agent may correct itself. None when there is not one that
/// can be read.
pub fn parse_check_block(text: &str) -> Option<(SpecCheck, SpecCheckReport)> {
    let start = text.rfind(FENCE_START)? + FENCE_START.len();
    // The JSON may have a fence inside, so it ends where it ends, not at the next fence.
    let mut values = serde_json::Deserializer::from_str(&text[start..]).into_iter();
    let written: WrittenCheck = values.next()?.ok()?;
    let check = SpecCheck::from_str_token(written.check.trim())?;
    let items = written.items.into_iter().map(|own| SpecCheckItem {
        level: SpecCheckLevel::from_str_token(own.level.trim()).unwrap_or(SpecCheckLevel::Gap),
        title: own.title,
        text: own.text.unwrap_or_default(),
        solved_in: own.solved_in.as_deref().and_then(CardStage::from_str_token),
    });
    let items = items.collect();
    Some((check, SpecCheckReport { summary: written.summary, items, outdated: false }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_check_tells_its_points_and_prose_is_not_one() {
        let text = "Read.\n```code-check\n{\"check\":\"analyze\",\"summary\":\"One\",\"items\":[\
            {\"level\":\"conflict\",\"title\":\"T014\",\"text\":\"Rounds\",\"solved_in\":\"tasks\"},\
            {\"level\":\"odd\",\"title\":\"SC-003\",\"solved_in\":\"nowhere\"}]}\n```";
        let (check, report) = parse_check_block(text).expect("check");
        assert_eq!((check, report.summary.as_str()), (SpecCheck::Analyze, "One"));
        assert_eq!(report.items[0].level, SpecCheckLevel::Conflict);
        assert_eq!(report.items[0].solved_in, Some(CardStage::Tasks));
        assert_eq!((report.items[1].level, report.items[1].solved_in), (SpecCheckLevel::Gap, None));
        assert_eq!(parse_check_block("All fine."), None);
        assert_eq!(parse_check_block("```code-check\n{\"check\":\"x\",\"items\":[]}\n```"), None);
    }
}
