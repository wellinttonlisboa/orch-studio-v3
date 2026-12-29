//! [`pieces_of`].

use domain::{MergeConflict, TextPiece};

use super::copy_merge::conflict_id;

/// Longer than what people write under a title, so that no line of a file looks like a marker.
pub(super) const MARKER_LETTERS: usize = 43;
/// What git writes after its markers.
pub(super) const NAMES: [&str; 3] =
    ["code-studio-project", "code-studio-before", "code-studio-copy"];

#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Settled,
    Project,
    Before,
    Copy,
}

/// Reads what `git merge-file --diff3` wrote.
pub(super) fn pieces_of(path: &str, merged: &str) -> Vec<TextPiece> {
    let marker = |letter: &str, name: &str| {
        let end = if name.is_empty() { String::new() } else { format!(" {name}") };
        letter.repeat(MARKER_LETTERS) + &end
    };
    let begins = marker("<", NAMES[0]);
    let before = marker("|", NAMES[1]);
    let middle = marker("=", "");
    let ends = marker(">", NAMES[2]);

    let mut pieces = Vec::new();
    let mut at = At::Settled;
    let mut settled = String::new();
    let mut sides = [String::new(), String::new(), String::new()];
    // In the project, counted as the file is there.
    let (mut line, mut places) = (1, Vec::<MergeConflict>::new());
    for own in merged.split_inclusive('\n') {
        let bare = own.trim_end_matches(['\n', '\r']);
        match at {
            At::Settled if bare == begins => {
                if !settled.is_empty() {
                    pieces.push(TextPiece::Settled(std::mem::take(&mut settled)));
                }
                at = At::Project;
            }
            At::Project if bare == before => at = At::Before,
            At::Before if bare == middle => at = At::Copy,
            At::Copy if bare == ends => {
                let [project, before, conversation] = std::mem::take(&mut sides);
                // The same change in two places is two conflicts.
                let same = |one: &&MergeConflict| {
                    (&one.project, &one.before, &one.conversation)
                        == (&project, &before, &conversation)
                };
                let nth = places.iter().filter(same).count().to_string();
                let id = conflict_id(&[path, &before, &project, &conversation, &nth]);
                let lines = project.lines().count();
                let conflict = MergeConflict { id, line, before, project, conversation };
                places.push(conflict.clone());
                pieces.push(TextPiece::Conflict(conflict));
                line += lines;
                at = At::Settled;
            }
            At::Settled => {
                settled.push_str(own);
                line += 1;
            }
            At::Project => sides[0].push_str(own),
            At::Before => sides[1].push_str(own),
            At::Copy => sides[2].push_str(own),
        }
    }
    if !settled.is_empty() {
        pieces.push(TextPiece::Settled(settled));
    }
    pieces
}
