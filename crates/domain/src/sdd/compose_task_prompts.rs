//! Takes from the documents of a card what matters for each of its tasks.

use super::error::SddError;
use super::markdown_section::{MarkdownSection, markdown_sections};
use super::parse_tasks_md::parse_tasks_md;
use super::task_prompt::TaskPrompt;
use super::task_prompt_part::{TaskPromptPart, TaskPromptPartKind};
use super::tasks_md_task_item::TasksMdTaskItem;

const TASKS: &str = "tasks.md";
const SPEC: &str = "spec.md";
const PLAN: &str = "plan.md";
const QUICKSTART: &str = "quickstart.md";
/// An excerpt shows where to look; the agent also receives the whole documents.
const MOST_CHARS: usize = 900;

/// Documents of a card, blank when missing.
#[derive(Debug, Clone, Copy, Default)]
pub struct TaskPromptDocuments<'a> {
    /// `tasks.md`.
    pub tasks: &'a str,
    /// `spec.md`.
    pub spec: &'a str,
    /// `plan.md`.
    pub plan: &'a str,
    /// `quickstart.md`.
    pub quickstart: &'a str,
}

/// Builds the prompt of every task, in the order of `tasks.md`.
pub fn compose_task_prompts(
    documents: TaskPromptDocuments<'_>,
) -> Result<Vec<TaskPrompt>, SddError> {
    let (spec, plan) = (markdown_sections(documents.spec), markdown_sections(documents.plan));
    let quickstart = markdown_sections(documents.quickstart);
    let tasks = parse_tasks_md(documents.tasks)?.tasks;
    Ok(tasks.into_iter().map(|task| compose(task, &spec, &plan, &quickstart)).collect())
}

/// The marks of a task line: `T004 [P] [US1] FR-002 …`.
struct Marks {
    id: Option<String>,
    parallel: bool,
    story: Option<String>,
    requirements: Vec<String>,
    paths: Vec<String>,
    title: String,
}

fn is_numbered(word: &str, prefix: &str) -> bool {
    word.strip_prefix(prefix)
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|own| own.is_ascii_digit()))
}

fn marks_of(label: &str) -> Marks {
    let mut marks = Marks {
        id: None,
        parallel: false,
        story: None,
        requirements: Vec::new(),
        paths: Vec::new(),
        title: String::new(),
    };
    let mut words = Vec::new();
    for raw in label.split_whitespace() {
        let word = raw.trim_matches(|own: char| !own.is_alphanumeric());
        if marks.id.is_none() && words.is_empty() && is_numbered(word, "T") {
            marks.id = Some(word.to_owned());
            continue;
        }
        if raw == "[P]" {
            marks.parallel = true;
            continue;
        }
        if raw.starts_with('[') && is_numbered(word, "US") {
            marks.story = Some(word.trim_start_matches("US").to_owned());
            continue;
        }
        if is_numbered(word, "FR-") || is_numbered(word, "SC-") {
            marks.requirements.push(word.to_owned());
        } else if word.contains('/') {
            marks.paths.push(word.to_owned());
        }
        words.push(raw);
    }
    marks.title = words.join(" ");
    marks
}

fn compose(
    task: TasksMdTaskItem,
    spec: &[MarkdownSection<'_>],
    plan: &[MarkdownSection<'_>],
    quickstart: &[MarkdownSection<'_>],
) -> TaskPrompt {
    let marks = marks_of(&task.label);
    let story = marks.story.as_ref().and_then(|number| story_section(spec, number));
    let own = TaskPromptPart {
        kind: TaskPromptPartKind::Task,
        document: TASKS,
        references: Vec::new(),
        text: marks.title.clone(),
    };
    let parts = [
        Some(own),
        requirements(&marks, spec, story),
        approach(&marks, plan),
        done_when(&marks, quickstart, story),
    ];
    TaskPrompt {
        id: marks.id.unwrap_or_else(|| format!("line-{}", task.line_index + 1)),
        title: marks.title,
        phase: task.phase,
        parallel: marks.parallel,
        checked: task.checked,
        line_index: task.line_index,
        parts: parts.into_iter().flatten().collect(),
    }
}

fn mentions(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(at, _)| {
        let next = text[at + id.len()..].chars().next();
        !next.is_some_and(|own| own.is_ascii_digit())
    })
}

fn story_section<'a>(
    sections: &'a [MarkdownSection<'a>],
    number: &str,
) -> Option<&'a MarkdownSection<'a>> {
    let (long, short) = (format!("User Story {number}"), format!("US{number}"));
    sections.iter().find(|own| mentions(own.title, &long) || mentions(own.title, &short))
}

/// The lines of the requirements that the task names or, without any, the story it belongs to.
fn requirements(
    marks: &Marks,
    spec: &[MarkdownSection<'_>],
    story: Option<&MarkdownSection<'_>>,
) -> Option<TaskPromptPart> {
    let part = |references, text: &str| TaskPromptPart {
        kind: TaskPromptPartKind::Requirements,
        document: SPEC,
        references,
        text: shortened(text),
    };
    let lines: Vec<&str> = spec
        .iter()
        .flat_map(|own| own.body.lines())
        .filter(|line| line.trim_start().starts_with(['-', '*', '|']))
        .filter(|line| marks.requirements.iter().any(|id| mentions(line, id)))
        .map(str::trim)
        .collect();
    if !lines.is_empty() {
        return Some(part(marks.requirements.clone(), &lines.join("\n")));
    }
    let story = story?;
    let first = story.body.trim().split("\n\n").next().unwrap_or_default();
    (!first.is_empty()).then(|| part(vec![story.title.to_owned()], first))
}

/// The sections of the plan that name a file or a requirement of the task, or its summary.
fn approach(marks: &Marks, plan: &[MarkdownSection<'_>]) -> Option<TaskPromptPart> {
    let about = |own: &&MarkdownSection<'_>| {
        marks.paths.iter().any(|path| own.body.contains(path.as_str()))
            || marks.requirements.iter().any(|id| mentions(&own.body, id))
    };
    let mut found: Vec<_> = plan.iter().filter(about).take(2).collect();
    if found.is_empty() {
        found.extend(plan.iter().find(|own| own.title.eq_ignore_ascii_case("summary")));
    }
    let text = found.iter().map(|own| own.body.trim()).collect::<Vec<_>>().join("\n\n");
    (!text.is_empty()).then(|| TaskPromptPart {
        kind: TaskPromptPartKind::Approach,
        document: PLAN,
        references: found
            .iter()
            .filter(|own| !own.title.is_empty())
            .map(|own| own.title.to_owned())
            .collect(),
        text: shortened(&text),
    })
}

/// The scenario that proves the task or, without one, the independent test of its story.
fn done_when(
    marks: &Marks,
    quickstart: &[MarkdownSection<'_>],
    story: Option<&MarkdownSection<'_>>,
) -> Option<TaskPromptPart> {
    let part = |document, title: &str, text: &str| TaskPromptPart {
        kind: TaskPromptPartKind::DoneWhen,
        document,
        references: vec![title.to_owned()],
        text: shortened(text),
    };
    let named = |own: &MarkdownSection<'_>| {
        let whole = format!("{}\n{}", own.title, own.body);
        marks.requirements.iter().any(|id| mentions(&whole, id))
            || marks.story.as_ref().is_some_and(|number| {
                mentions(&whole, &format!("User Story {number}"))
                    || mentions(&whole, &format!("US{number}"))
            })
    };
    if let Some(own) = quickstart.iter().find(|own| !own.body.trim().is_empty() && named(own)) {
        return Some(part(QUICKSTART, own.title, own.body.trim()));
    }
    let story = story?;
    let test = story.body.lines().find(|line| line.contains("Independent Test"))?;
    Some(part(SPEC, story.title, test.trim()))
}

fn shortened(text: &str) -> String {
    let text = text.trim();
    if text.chars().count() <= MOST_CHARS {
        return text.to_owned();
    }
    let short: String = text.chars().take(MOST_CHARS).collect();
    format!("{}…", short.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TASKS_MD: &str = "# Tasks\n\n## Phase 2: Foundational\n- [x] T001 Add the field\n\n\
        ## Phase 3: User Story 1\n- [ ] T004 [P] [US1] Round per item (FR-004) in \
        src/invoice/discount.ts\n- [ ] T005 [US1] Receive the discount\n- [ ] Clean up\n";
    const SPEC_MD: &str = "# Spec\n\n### User Story 1 - Discount per item (Priority: P1)\n\n\
        The manager gives a discount.\n\nMore.\n\n**Independent Test**: Issue one invoice.\n\n\
        ## Requirements\n- **FR-004**: Round half up\n- **FR-0041**: Another\n";
    const PLAN_MD: &str = "# Plan\n\n## Summary\n\nInside the domain.\n\n## Files\n\n\
        `src/invoice/discount.ts` holds the calculation.\n";

    fn prompts(quickstart: &str) -> Vec<TaskPrompt> {
        let documents =
            TaskPromptDocuments { tasks: TASKS_MD, spec: SPEC_MD, plan: PLAN_MD, quickstart };
        compose_task_prompts(documents).expect("prompts")
    }

    fn part(prompt: &TaskPrompt, kind: TaskPromptPartKind) -> (&str, &str) {
        let part = prompt.parts.iter().find(|own| own.kind == kind).expect("part");
        (part.document, &part.text)
    }

    #[test]
    fn a_task_takes_what_the_documents_say_about_it() {
        let all = prompts("## Check US1\n\nThree items give 27.15.\n");
        let task = &all[1];
        assert_eq!((task.id.as_str(), task.parallel, task.checked), ("T004", true, false));
        assert_eq!(task.title, "Round per item (FR-004) in src/invoice/discount.ts");
        let requirements = part(task, TaskPromptPartKind::Requirements);
        assert_eq!(requirements, ("spec.md", "- **FR-004**: Round half up"));
        let approach = part(task, TaskPromptPartKind::Approach);
        assert_eq!(approach.1, "`src/invoice/discount.ts` holds the calculation.");
        let done = part(task, TaskPromptPartKind::DoneWhen);
        assert_eq!(done, ("quickstart.md", "Three items give 27.15."));
    }

    #[test]
    fn a_task_that_names_no_requirement_follows_its_story() {
        let all = prompts("");
        let task = &all[2];
        let requirements = part(task, TaskPromptPartKind::Requirements);
        assert_eq!(requirements.1, "The manager gives a discount.");
        assert_eq!(part(task, TaskPromptPartKind::Approach).1, "Inside the domain.");
        let done = part(task, TaskPromptPartKind::DoneWhen);
        assert_eq!(done, ("spec.md", "**Independent Test**: Issue one invoice."));
    }

    #[test]
    fn a_task_without_marks_still_has_a_place() {
        let all = prompts("");
        assert_eq!(all[3].id, "line-9");
        assert_eq!(all[3].guidance_path(), "prompts/line-9.md");
        assert!(all[0].checked);
    }
}
