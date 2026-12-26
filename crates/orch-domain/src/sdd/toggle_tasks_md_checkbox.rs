//! Toggle one checklist row in `tasks.md` source.

use super::error::SddError;
use super::parse_tasks_md::parse_tasks_md;
use super::tasks_md_checkbox::{find_task_checkbox_marker, opposite_task_checkbox_marker};

/// Toggles the task at `line_index` and returns updated file contents.
pub fn toggle_tasks_md_checkbox(content: &str, line_index: u32) -> Result<String, SddError> {
    let summary = parse_tasks_md(content)?;
    let target = summary
        .tasks
        .iter()
        .find(|task| task.line_index == line_index)
        .ok_or_else(|| SddError::TasksToggle(format!("no task at line {line_index}")))?;

    let mut lines: Vec<String> = content.lines().map(str::to_owned).collect();
    let line = lines
        .get(line_index as usize)
        .ok_or_else(|| SddError::TasksToggle(format!("line {line_index} out of range")))?;
    let trimmed = line.trim_start();
    let indent = line.len().saturating_sub(trimmed.len());
    let Some((marker, checked, rest)) = find_task_checkbox_marker(trimmed) else {
        return Err(SddError::TasksToggle(format!("line {line_index} is not a checkbox task")));
    };
    if checked != target.checked {
        return Err(SddError::TasksToggle(format!("line {line_index} checkbox state mismatch")));
    }
    let opposite = opposite_task_checkbox_marker(marker).ok_or_else(|| {
        SddError::TasksToggle(format!("line {line_index} has unsupported checkbox marker"))
    })?;
    lines[line_index as usize] = format!("{}{opposite}{rest}", &line[..indent]);
    let mut rebuilt = lines.join("\n");
    if content.ends_with('\n') {
        rebuilt.push('\n');
    }
    Ok(rebuilt)
}
