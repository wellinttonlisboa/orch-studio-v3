//! Parses the ```code-findings block of a code review.

use domain::{CardReviewReport, ReviewFinding, ReviewFindingSeverity};
use serde::Deserialize;

const FENCE_START: &str = "```code-findings";

/// What the agent concluded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedCodeReview {
    pub summary: String,
    pub findings: Vec<ReviewFinding>,
}

#[derive(Deserialize)]
struct WrittenReview {
    #[serde(default)]
    summary: String,
    findings: Vec<WrittenFinding>,
}

#[derive(Deserialize)]
struct WrittenFinding {
    severity: String,
    title: String,
    #[serde(default)]
    explanation: Option<String>,
    #[serde(default)]
    suggestion: Option<String>,
    #[serde(default)]
    file: Option<String>,
    #[serde(default)]
    line: Option<u32>,
    #[serde(default)]
    about: Option<String>,
}

/// The last review in the text, since an agent may correct itself. None when there is not one that
/// can be read.
pub fn parse_findings_block(text: &str) -> Option<ParsedCodeReview> {
    let start = text.rfind(FENCE_START)? + FENCE_START.len();
    // The JSON may have a fence inside, so it ends where it ends, not at the next fence.
    let mut values = serde_json::Deserializer::from_str(&text[start..]).into_iter();
    let written: WrittenReview = values.next()?.ok()?;
    let findings = written.findings.into_iter().enumerate().map(|(index, own)| {
        let severity = ReviewFindingSeverity::from_str_token(own.severity.trim())
            // One it did not learn still deserves a look.
            .unwrap_or(ReviewFindingSeverity::Major);
        let id = format!("{}{}", CardReviewReport::CODE_REVIEW, index + 1);
        let finding = ReviewFinding::new(id, severity, own.title).explained(
            own.explanation.unwrap_or_default(),
            own.suggestion.unwrap_or_default(),
            own.about.unwrap_or_default(),
        );
        match own.file.filter(|path| !path.trim().is_empty()) {
            Some(path) => finding.with_location(path, own.line),
            None => finding,
        }
    });
    Some(ParsedCodeReview { summary: written.summary, findings: findings.collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_review_tells_its_findings_even_with_code_inside() {
        let text = "I looked.\n```code-findings\n{\"summary\":\"Almost\",\"findings\":[\
            {\"severity\":\"blocker\",\"title\":\"No limit\",\"explanation\":\"```ts\\nx\\n```\",\
            \"file\":\"src/a.ts\",\"line\":42,\"about\":\"FR-002\"},\
            {\"severity\":\"odd\",\"title\":\"Slow\",\"file\":null}]}\n```\nDone.";
        let review = parse_findings_block(text).expect("review");
        assert_eq!(review.summary, "Almost");
        let [first, second] = review.findings.as_slice() else { panic!("two findings") };
        assert_eq!((first.id(), first.severity()), ("review-1", ReviewFindingSeverity::Blocker));
        assert_eq!((first.file_path(), first.line()), (Some("src/a.ts"), Some(42)));
        assert_eq!(first.reference(), "FR-002");
        assert_eq!((second.severity(), second.file_path()), (ReviewFindingSeverity::Major, None));
    }

    #[test]
    fn a_review_without_problems_is_a_review_and_prose_is_not() {
        let clean = parse_findings_block("```code-findings\n{\"findings\":[]}\n```");
        assert!(clean.expect("review").findings.is_empty());
        assert_eq!(parse_findings_block("It looks good."), None);
        assert_eq!(parse_findings_block("```code-findings\nnone\n```"), None);
    }
}
