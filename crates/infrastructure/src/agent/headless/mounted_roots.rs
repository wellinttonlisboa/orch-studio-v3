//! Additional roots mounted into a headless run.

use domain::{AdditionalRoot, AgentTask};

/// Prompt note that names every mounted root and whether it may be written.
#[must_use]
pub(super) fn mounted_roots_note(roots: &[AdditionalRoot]) -> Option<String> {
    if roots.is_empty() {
        return None;
    }
    let mut lines = vec![
        "Additional workspace roots for this run. Do not write into a root marked read-only."
            .to_owned(),
    ];
    for root in roots {
        let access = if root.may_write() { "writable" } else { "read-only" };
        lines.push(format!("- {} ({access}): {}", root.label(), root.path()));
    }
    Some(lines.join("\n"))
}

/// Task whose prompt names the mounted roots.
#[must_use]
pub(super) fn task_with_mounted_roots(task: &AgentTask) -> AgentTask {
    let Some(note) = mounted_roots_note(&task.additional_roots) else {
        return task.clone();
    };
    let mut next = task.clone();
    next.prompt = format!("{note}\n\n{}", task.prompt);
    next
}

/// `--add-dir` for each mounted root.
pub(super) fn push_add_dir(args: &mut Vec<String>, roots: &[AdditionalRoot]) {
    for root in roots {
        args.extend(["--add-dir".to_owned(), root.path().to_owned()]);
    }
}

/// Claude deny rules that keep a read-only root from being edited.
#[must_use]
pub(super) fn claude_read_only_denies(roots: &[AdditionalRoot]) -> Vec<String> {
    roots
        .iter()
        .filter(|root| !root.may_write())
        .map(|root| format!("Edit({})", absolute_rule(root.path())))
        .collect()
}

/// Absolute path as Claude permission rules want it.
#[must_use]
pub(super) fn absolute_rule(folder: &str) -> String {
    let folder = folder.replace('\\', "/");
    let folder = match folder.split_once(":/") {
        Some((drive, rest)) => format!("/{}/{rest}", drive.to_lowercase()),
        None => folder,
    };
    let trimmed = folder.trim_end_matches('/');
    format!("/{trimmed}/**")
}

#[cfg(test)]
mod tests {
    use domain::{AdditionalRoot, AdditionalRootId, OverlayMode};

    use super::{absolute_rule, claude_read_only_denies, mounted_roots_note, push_add_dir};

    fn root(path: &str, read_only: bool) -> AdditionalRoot {
        AdditionalRoot::new(
            AdditionalRootId::new("r1").expect("id"),
            "Docs",
            path,
            read_only,
            if read_only { OverlayMode::ReadOnlyMount } else { OverlayMode::WritableOverlay },
        )
        .expect("root")
    }

    #[test]
    fn add_dir_is_repeated_for_each_root() {
        let mut args = Vec::new();
        push_add_dir(&mut args, &[root("/docs", true), root("/lib", false)]);
        assert_eq!(args, ["--add-dir", "/docs", "--add-dir", "/lib"]);
    }

    #[test]
    fn claude_denies_writes_only_on_read_only_roots() {
        let denies = claude_read_only_denies(&[root("/docs", true), root("/lib", false)]);
        assert_eq!(denies, ["Edit(//docs/**)"]);
        assert!(mounted_roots_note(&[root("/docs", true)]).expect("note").contains("read-only"));
        assert_eq!(absolute_rule(r"C:\lib"), "//c/lib/**");
    }
}
