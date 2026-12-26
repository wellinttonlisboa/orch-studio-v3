//! Pure parser for markdown task checklists.

use super::error::SddError;
use super::tasks_md_summary::TasksMdSummary;
use super::tasks_md_task_item::TasksMdTaskItem;

fn parse_checkbox_line(line: &str) -> Option<(bool, String)> {
    let trimmed = line.trim();
    if let Some(rest) = trimmed.strip_prefix("- [x] ").or_else(|| trimmed.strip_prefix("- [X] ")) {
        return Some((true, rest.trim().to_owned()));
    }
    if let Some(rest) = trimmed.strip_prefix("- [ ] ") {
        return Some((false, rest.trim().to_owned()));
    }
    None
}

/// Parses `tasks.md` content into structured checklist rows grouped by `##` phases.
pub fn parse_tasks_md(content: &str) -> Result<TasksMdSummary, SddError> {
    let mut tasks = Vec::new();
    let mut current_phase: Option<String> = None;
    for (line_index, line) in content.lines().enumerate() {
        if let Some(heading) = line.strip_prefix("## ") {
            let phase = heading.trim();
            if !phase.is_empty() {
                current_phase = Some(phase.to_owned());
            }
            continue;
        }
        if let Some((checked, label)) = parse_checkbox_line(line) {
            if label.is_empty() {
                continue;
            }
            tasks.push(TasksMdTaskItem {
                line_index: line_index as u32,
                phase: current_phase.clone(),
                checked,
                label,
            });
        }
    }
    Ok(TasksMdSummary::from_tasks(tasks))
}

#[cfg(test)]
mod tests {
    use super::parse_tasks_md;
    use crate::sdd::toggle_tasks_md_checkbox;

    #[test]
    fn parses_phases_and_counts() {
        let md = "## Phase 1\n- [ ] One\n- [x] Two\n";
        let summary = parse_tasks_md(md).expect("parse");
        assert_eq!(summary.total, 2);
        assert_eq!(summary.completed, 1);
    }

    #[test]
    fn toggles_checkbox_line() {
        let md = "- [ ] Task A\n";
        let updated = toggle_tasks_md_checkbox(md, 0).expect("toggle");
        assert!(updated.contains("- [x] Task A"));
    }
}
