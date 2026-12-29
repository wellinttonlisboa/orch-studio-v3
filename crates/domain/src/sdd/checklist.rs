//! The checklist of the requirements: `checklists/requirements.md`.

use super::tasks_md_checkbox::{find_task_checkbox_marker, opposite_task_checkbox_marker};

/// Where it is, in the folder of the card.
pub const CHECKLIST_PATH: &str = "checklists/requirements.md";
/// Mark of a point that the spec does not answer.
const GAP: &str = "gap";

/// A question about the text of the requirements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecklistItem {
    /// `CHK001`.
    pub id: String,
    /// The question.
    pub text: String,
    /// Requirement that it is about, or empty.
    pub about: String,
    /// Whether the spec says nothing about it.
    pub gap: bool,
    /// Whether a person said that it is fine.
    pub checked: bool,
}

fn item_of(line: &str) -> Option<ChecklistItem> {
    let (_, checked, rest) = find_task_checkbox_marker(line.trim())?;
    let (id, text) = rest.trim().split_once(char::is_whitespace)?;
    let number = id.strip_prefix("CHK")?;
    if number.is_empty() || !number.chars().all(|own| own.is_ascii_digit()) {
        return None;
    }
    let text = text.trim().trim_start_matches(['-', '–']).trim();
    let marked = text.strip_suffix(']').and_then(|own| own.rsplit_once('['));
    let (text, mark) = marked.unwrap_or((text, ""));
    let mut about = Vec::new();
    let mut gap = false;
    for own in mark.split(',').map(str::trim).filter(|own| !own.is_empty()) {
        if own.eq_ignore_ascii_case(GAP) {
            gap = true;
        } else {
            about.push(own);
        }
    }
    Some(ChecklistItem {
        id: id.to_owned(),
        text: text.trim().to_owned(),
        about: about.join(", "),
        gap,
        checked,
    })
}

/// Reads the questions. A line that is not one says nothing.
#[must_use]
pub fn parse_checklist(text: &str) -> Vec<ChecklistItem> {
    text.lines().filter_map(item_of).collect()
}

fn with_ticks(text: &str, ticked: impl Fn(&ChecklistItem) -> bool) -> String {
    let lines = text.lines().map(|line| {
        let (Some(item), Some((marker, checked, rest))) =
            (item_of(line), find_task_checkbox_marker(line.trim()))
        else {
            return line.to_owned();
        };
        if ticked(&item) == checked {
            return line.to_owned();
        }
        format!("{}{rest}", opposite_task_checkbox_marker(marker).unwrap_or(marker))
    });
    lines.collect::<Vec<_>>().join("\n") + "\n"
}

/// Ticks a question, or takes the tick off. None when there is no such question.
#[must_use]
pub fn tick_checklist(text: &str, id: &str, checked: bool) -> Option<String> {
    parse_checklist(text).iter().find(|own| own.id == id)?;
    Some(with_ticks(text, |own| if own.id == id { checked } else { own.checked }))
}

/// A checklist that an agent wrote again. Only what a person ticked stays ticked, and only while
/// the question is the same.
#[must_use]
pub fn renewed_checklist(before: &str, now: &str) -> String {
    let before = parse_checklist(before);
    with_ticks(now, |own| {
        before.iter().any(|old| old.checked && old.text == own.text && old.about == own.about)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT: &str = "# Requirements\n\n\
        - [ ] CHK001 - Who gives a discount? [FR-002]\n\
        - [x] CHK002 How long is the document kept? [Gap, FR-009]\n\
        - [ ] Not a question of the list\n";

    #[test]
    fn a_question_tells_its_requirement_and_what_the_spec_misses() {
        let [first, second] = parse_checklist(TEXT).try_into().expect("two questions");
        assert_eq!((first.id.as_str(), first.about.as_str()), ("CHK001", "FR-002"));
        assert_eq!(first.text, "Who gives a discount?");
        assert!(!first.gap && !first.checked);
        assert_eq!((second.about.as_str(), second.gap, second.checked), ("FR-009", true, true));
    }

    #[test]
    fn only_a_person_ticks() {
        let ticked = tick_checklist(TEXT, "CHK001", true).expect("ticked");
        assert!(ticked.contains("- [x] CHK001 - Who gives a discount? [FR-002]"));
        assert!(ticked.starts_with("# Requirements\n\n"));
        assert_eq!(tick_checklist(TEXT, "CHK009", true), None);

        let again = "- [x] CHK001 Who gives a discount? [FR-002]\n- [x] CHK002 New? [FR-001]\n";
        let kept: Vec<_> = parse_checklist(&renewed_checklist(&ticked, again));
        assert_eq!(kept.iter().map(|own| own.checked).collect::<Vec<_>>(), [true, false]);
        assert!(!parse_checklist(&renewed_checklist("", again)).iter().any(|own| own.checked));
    }
}
