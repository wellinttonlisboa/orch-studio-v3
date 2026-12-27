//! [`FileDiff`].

use crate::agent_output::DiffLineKind;

/// A line of a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffHunkLine {
    /// What happened to it.
    pub kind: DiffLineKind,
    /// Its number before.
    pub old_number: Option<u32>,
    /// Its number now.
    pub new_number: Option<u32>,
    /// The text, without the sign.
    pub text: String,
}

/// What changed in a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileDiff {
    /// Its path now, or the last one when it is gone.
    pub path: String,
    /// Its path before, when it was another one.
    pub previous_path: Option<String>,
    /// Parts of the file that changed, in order.
    pub hunks: Vec<Vec<DiffHunkLine>>,
    /// Whether the server left the lines out, because they are too many.
    pub left_out: bool,
}

impl FileDiff {
    /// Reads the text of `git diff` for one file, from the first `@@` on.
    #[must_use]
    pub fn read_hunks(diff: &str) -> Vec<Vec<DiffHunkLine>> {
        let mut hunks: Vec<Vec<DiffHunkLine>> = Vec::new();
        let (mut old, mut new) = (0_u32, 0_u32);
        for line in diff.lines() {
            if let Some((before, now)) = starts(line) {
                (old, new) = (before, now);
                hunks.push(Vec::new());
                continue;
            }
            let Some(hunk) = hunks.last_mut() else { continue };
            let (kind, text) = match line.split_at_checked(1) {
                Some(("+", text)) => (DiffLineKind::Added, text),
                Some(("-", text)) => (DiffLineKind::Removed, text),
                Some((" ", text)) => (DiffLineKind::Context, text),
                // Some servers leave out the space of an empty line.
                None => (DiffLineKind::Context, ""),
                // "\\ No newline at end of file".
                Some(_) => continue,
            };
            let (is_old, is_new) = (kind != DiffLineKind::Added, kind != DiffLineKind::Removed);
            hunk.push(DiffHunkLine {
                kind,
                old_number: is_old.then_some(old),
                new_number: is_new.then_some(new),
                text: text.to_owned(),
            });
            old = old.saturating_add(u32::from(is_old));
            new = new.saturating_add(u32::from(is_new));
        }
        hunks
    }

    /// Lines added and removed.
    #[must_use]
    pub fn counts(&self) -> (usize, usize) {
        let count = |kind| self.hunks.iter().flatten().filter(|own| own.kind == kind).count();
        (count(DiffLineKind::Added), count(DiffLineKind::Removed))
    }
}

/// First lines of a hunk, before and now, from `@@ -20,7 +20,9 @@`.
fn starts(line: &str) -> Option<(u32, u32)> {
    let (old, rest) = line.strip_prefix("@@ -")?.split_once(" +")?;
    let (new, _) = rest.split_once(" @@")?;
    let first = |own: &str| own.split(',').next()?.parse().ok();
    Some((first(old)?, first(new)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_knows_its_numbers() {
        let diff = "@@ -20,3 +20,3 @@ fn a() {\n a\n-b\n+c\n\n@@ -40 +40,2 @@\n x\n+--- y\n\\ No newline at end of file\n";
        let hunks = FileDiff::read_hunks(diff);
        let seen: Vec<_> = hunks
            .iter()
            .flatten()
            .map(|own| (own.old_number, own.new_number, own.text.as_str()))
            .collect();
        assert_eq!(
            seen,
            [
                (Some(20), Some(20), "a"),
                (Some(21), None, "b"),
                (None, Some(21), "c"),
                (Some(22), Some(22), ""),
                (Some(40), Some(40), "x"),
                (None, Some(41), "--- y"),
            ]
        );
        let file = FileDiff { path: "a".to_owned(), previous_path: None, hunks, left_out: false };
        assert_eq!(file.counts(), (2, 1));
        assert!(FileDiff::read_hunks("Binary files differ").is_empty());
    }
}
