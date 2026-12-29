//! [`appended_tasks`].

use super::error::SddError;
use super::parse_tasks_md::parse_tasks_md;

/// A `tasks.md` that got tasks at its end. None when one of before was lost, changed, or opened
/// again: what is missing is a new task, and the history of the others stays.
pub fn appended_tasks(before: &str, now: &str) -> Result<Option<String>, SddError> {
    let (before, after) = (parse_tasks_md(before)?.tasks, parse_tasks_md(now)?.tasks);
    let same = before.len() <= after.len()
        && before.iter().zip(&after).all(|(old, new)| {
            old.label == new.label && old.checked == new.checked && old.phase == new.phase
        });
    Ok(same.then(|| now.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_there_stays() {
        let before = "## Phase 1\n- [x] T001 One\n- [ ] T002 Two\n";
        let more = format!("{before}## Phase 2\n- [ ] T003 Three\n");
        assert_eq!(appended_tasks(before, &more).expect("read").as_deref(), Some(more.as_str()));
        for lost in ["## Phase 1\n- [x] T001 One\n", "## Phase 1\n- [ ] T001 One\n- [ ] T002 Two\n"]
        {
            assert_eq!(appended_tasks(before, lost).expect("read"), None);
        }
    }
}
