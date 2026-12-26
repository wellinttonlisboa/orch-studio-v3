//! Pure parser for markdown task checklists.

use super::error::SddError;
use super::tasks_md_checkbox::find_task_checkbox_marker;
use super::tasks_md_summary::TasksMdSummary;
use super::tasks_md_task_item::TasksMdTaskItem;

fn parse_checkbox_line(line: &str) -> Option<(bool, String)> {
    let trimmed = line.trim();
    find_task_checkbox_marker(trimmed).map(|(_, checked, rest)| (checked, rest.trim().to_owned()))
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

    #[test]
    fn parses_and_toggles_uppercase_x_and_asterisk_markers() {
        let md = "* [X] Done item\n- [ ] Todo\n";
        let summary = parse_tasks_md(md).expect("parse");
        assert_eq!(summary.completed, 1);
        let toggled = toggle_tasks_md_checkbox(md, 0).expect("toggle uppercase");
        assert!(toggled.contains("* [ ] Done item"));
        let toggled_todo = toggle_tasks_md_checkbox(md, 1).expect("toggle todo");
        assert!(toggled_todo.contains("- [x] Todo"));
    }
}
