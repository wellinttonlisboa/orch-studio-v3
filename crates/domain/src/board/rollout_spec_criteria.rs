//! [`bootstrap_rollout_validation_items`] — default homolog checklist from `spec.md`.

use super::rollout_validation_item::RolloutValidationItem;
use super::validation_check_kind::ValidationCheckKind;

const REGRESSION_CODE: &str = "REGRESSION";
const REGRESSION_LABEL: &str = "Regression smoke suite";

/// Builds default validation rows from optional `spec.md` content.
#[must_use]
pub fn bootstrap_rollout_validation_items(spec_md: Option<&str>) -> Vec<RolloutValidationItem> {
    let mut items = parse_criterion_items(spec_md);
    if items.is_empty() {
        items.push(RolloutValidationItem::new(
            "criterion-1",
            ValidationCheckKind::Criterion,
            "CRITERION-1",
            "Primary acceptance criterion",
        ));
    }
    items.push(RolloutValidationItem::new(
        "regression",
        ValidationCheckKind::Regression,
        REGRESSION_CODE,
        REGRESSION_LABEL,
    ));
    items
}

fn parse_criterion_items(spec_md: Option<&str>) -> Vec<RolloutValidationItem> {
    let Some(body) = spec_md else {
        return Vec::new();
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut items = Vec::new();
    for line in body.lines() {
        let upper = line.to_ascii_uppercase();
        for token in upper.split(|c: char| !c.is_ascii_alphanumeric() && c != '-') {
            if let Some(code) = token.strip_prefix("CRITERION-")
                && !code.is_empty()
                && code.chars().all(|c| c.is_ascii_digit())
            {
                let full = format!("CRITERION-{code}");
                if seen.insert(full.clone()) {
                    let label = criterion_label_from_line(line);
                    let id = format!("criterion-{code}");
                    items.push(RolloutValidationItem::new(
                        id,
                        ValidationCheckKind::Criterion,
                        full,
                        label,
                    ));
                }
            }
        }
    }
    items
}

fn criterion_label_from_line(line: &str) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return "Acceptance criterion".to_owned();
    }
    let without_checkbox = trimmed
        .strip_prefix("- [ ]")
        .or_else(|| trimmed.strip_prefix("- [x]"))
        .or_else(|| trimmed.strip_prefix("- "))
        .unwrap_or(trimmed);
    without_checkbox.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::ValidationCheckStatus;

    #[test]
    fn parses_criterion_tokens_and_always_adds_regression() {
        let spec = "# Spec\n\n- [ ] CRITERION-1 user can sign in\n- [ ] CRITERION-2 audit log\n";
        let items = bootstrap_rollout_validation_items(Some(spec));
        assert_eq!(items.len(), 3);
        assert_eq!(items[0].code(), "CRITERION-1");
        assert_eq!(items[1].code(), "CRITERION-2");
        assert_eq!(items[2].code(), REGRESSION_CODE);
        assert_eq!(items[2].status(), ValidationCheckStatus::Pending);
    }

    #[test]
    fn defaults_single_criterion_when_spec_empty() {
        let items = bootstrap_rollout_validation_items(None);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].code(), "CRITERION-1");
        assert_eq!(items[1].code(), REGRESSION_CODE);
    }
}
