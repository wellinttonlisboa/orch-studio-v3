//! [`next_task_group`].

use super::task_prompt::TaskPrompt;

/// More than this in one run and it is not a small piece of work anymore.
const MOST_TOGETHER: usize = 4;

/// What one run does next: the first open task, with the ones right after it that go together.
///
/// A task marked `[P]` touches other files than its neighbours and waits for none of them. Empty
/// when every task is done.
#[must_use]
pub fn next_task_group(tasks: &[TaskPrompt]) -> &[TaskPrompt] {
    let Some(first) = tasks.iter().position(|own| !own.checked) else { return &[] };
    let rest = &tasks[first..];
    if !rest[0].parallel {
        return &rest[..1];
    }
    let together = |own: &&TaskPrompt| own.parallel && !own.checked && own.phase == rest[0].phase;
    let many = rest.iter().take(MOST_TOGETHER).take_while(together).count();
    &rest[..many]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sdd::{TaskPromptDocuments, compose_task_prompts};

    fn next(tasks: &str) -> Vec<String> {
        let documents = TaskPromptDocuments { tasks, ..TaskPromptDocuments::default() };
        let tasks = compose_task_prompts(documents).expect("tasks");
        next_task_group(&tasks).iter().map(|own| own.id.clone()).collect()
    }

    #[test]
    fn one_task_at_a_time_and_the_ones_that_go_together() {
        assert_eq!(next("- [x] T001 a\n- [ ] T002 b\n- [ ] T003 [P] c\n"), ["T002"]);
        let group = "## One\n- [ ] T001 [P] a\n- [ ] T002 [P] b\n- [ ] T003 c\n- [ ] T004 [P] d\n";
        assert_eq!(next(group), ["T001", "T002"]);
        let phases = "## One\n- [ ] T001 [P] a\n## Two\n- [ ] T002 [P] b\n";
        assert_eq!(next(phases), ["T001"], "a phase ends before the next one begins");
        let many = "- [ ] T001 [P] a\n".repeat(7);
        assert_eq!(next(&many).len(), 4);
        assert!(next("- [x] T001 a\n").is_empty());
    }
}
