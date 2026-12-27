//! Lines of a change, from what each CLI tells about it.

use domain::{DiffLine, DiffLineKind};

/// Lines around a change that help to find it.
const CONTEXT: usize = 2;

fn line(kind: DiffLineKind, number: Option<u32>, text: &str) -> DiffLine {
    DiffLine { kind, number, text: text.to_owned() }
}

/// Every line is new.
pub(super) fn created(text: &str) -> Vec<DiffLine> {
    text.lines()
        .zip(1..)
        .map(|(own, number)| line(DiffLineKind::Added, Some(number), own))
        .collect()
}

/// Every line is gone.
pub(super) fn deleted(text: &str) -> Vec<DiffLine> {
    text.lines()
        .zip(1..)
        .map(|(own, number)| line(DiffLineKind::Removed, Some(number), own))
        .collect()
}

/// A piece of text replaced by another. Its place in the file is unknown.
pub(super) fn replaced(old: &str, new: &str) -> Vec<DiffLine> {
    let (old, new): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    let shortest = old.len().min(new.len());
    let same = |pair: &(&&str, &&str)| pair.0 == pair.1;
    let head = old.iter().zip(&new).take_while(same).count();
    let tail =
        old.iter().rev().zip(new.iter().rev()).take(shortest - head).take_while(same).count();
    let context = |lines: &[&str]| -> Vec<DiffLine> {
        lines.iter().map(|own| line(DiffLineKind::Context, None, own)).collect()
    };
    let mut lines = context(&old[head.saturating_sub(CONTEXT)..head]);
    lines.extend(
        old[head..old.len() - tail].iter().map(|own| line(DiffLineKind::Removed, None, own)),
    );
    lines
        .extend(new[head..new.len() - tail].iter().map(|own| line(DiffLineKind::Added, None, own)));
    lines.extend(context(&new[new.len() - tail..new.len() - tail + tail.min(CONTEXT)]));
    lines
}

/// The hunks of a unified diff. Lines before the first hunk are headers.
pub(super) fn unified(diff: &str) -> Vec<DiffLine> {
    let mut lines = Vec::new();
    let mut place = None;
    for own in diff.lines() {
        if let Some(header) = own.strip_prefix("@@") {
            place = hunk_start(header);
        } else if let Some(place) = &mut place {
            lines.extend(signed(own, place));
        }
    }
    lines
}

/// Lines with their sign in front, from the numbers of the old and of the new file.
pub(super) fn signed(own: &str, (old, new): &mut (u32, u32)) -> Option<DiffLine> {
    let step = |number: &mut u32| {
        let now = *number;
        *number += 1;
        Some(now)
    };
    if let Some(text) = own.strip_prefix('+') {
        return Some(line(DiffLineKind::Added, step(new), text));
    }
    if let Some(text) = own.strip_prefix('-') {
        return Some(line(DiffLineKind::Removed, step(old), text));
    }
    // "\\ No newline at end of file"
    if own.starts_with('\\') {
        return None;
    }
    step(old);
    Some(line(DiffLineKind::Context, step(new), own.strip_prefix(' ').unwrap_or(own)))
}

/// Numbers of ` -21,3 +21,4 @@`.
fn hunk_start(header: &str) -> Option<(u32, u32)> {
    let mut parts = header.split_whitespace();
    let mut start = |sign| parts.next()?.strip_prefix(sign)?.split(',').next()?.parse::<u32>().ok();
    Some((start('-')?, start('+')?))
}

#[cfg(test)]
mod tests {
    use super::{replaced, unified};

    fn show(lines: &[domain::DiffLine]) -> Vec<String> {
        let sign = |line: &domain::DiffLine| match line.kind {
            domain::DiffLineKind::Context => ' ',
            domain::DiffLineKind::Added => '+',
            domain::DiffLineKind::Removed => '-',
        };
        lines
            .iter()
            .map(|own| {
                let number = own.number.map(|number| number.to_string()).unwrap_or_default();
                format!("{number}{}{}", sign(own), own.text)
            })
            .collect()
    }

    #[test]
    fn a_replacement_shows_only_what_changed() {
        let lines = replaced("a\nb\nc\nd\ne", "a\nb\nX\nd\ne");
        assert_eq!(show(&lines), [" a", " b", "-c", "+X", " d", " e"]);
        assert_eq!(show(&replaced("a", "a\na")), [" a", "+a"]);
        assert_eq!(show(&replaced("", "new")), ["+new"]);
    }

    #[test]
    fn a_unified_diff_keeps_the_numbers_of_the_file() {
        let diff = "--- a/x\n+++ b/x\n@@ -21,2 +21,2 @@\n keep\n-old\n+new\n";
        assert_eq!(show(&unified(diff)), ["21 keep", "22-old", "22+new"]);
    }
}
