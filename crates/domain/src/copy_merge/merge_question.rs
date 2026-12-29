//! [`merge_question`].

use std::fmt::Write as _;

use super::conflicted_file::{ConflictedFile, FileConflict};
use super::merge_conflict::MergeConflict;
use super::text_piece::TextPiece;

/// Label of the block where an agent answers.
pub const MERGE_BLOCK: &str = "code-merge";
/// Some CLIs take the prompt as an argument. The rest waits for the person.
const MOST_LETTERS: usize = 60_000;
/// Lines around a conflict that tell where it is.
const LINES_AROUND: usize = 8;

/// What to ask an agent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeQuestion {
    /// The words.
    pub text: String,
    /// The conflicts that are in them.
    pub ids: Vec<String>,
}

/// Asks an agent to propose how these conflicts end. None when it can say nothing about them, as
/// with two pictures.
#[must_use]
pub fn merge_question(files: &[ConflictedFile], wanted: &[String]) -> Option<MergeQuestion> {
    let mut text = format!(
        "The work of this conversation goes to the project now, and the project changed after the \
         copy was made. Below is each place that both sides changed. For each one, propose the \
         lines that keep what both changes are for. Read what you need, and change no file: a \
         person checks each proposal and the app writes it.\n\n\
         Answer with a fenced ```{MERGE_BLOCK}``` block that has a JSON array: \
         [{{\"id\":\"...\",\"text\":\"...\",\"why\":\"...\"}}]. `text` has the whole lines that \
         take the place of the conflict, with their indentation. In the place of `text`, \
         \"use\":\"project\" or \"use\":\"conversation\" keeps one side as it is, and that is the \
         only answer for a file that one side deleted. `why` says the reason in one or two \
         sentences, in the language of the person. When you cannot tell what is right, leave the \
         conflict out and say why outside of the block."
    );
    let mut ids = Vec::new();
    for file in files {
        for (id, told) in told_conflicts(file) {
            let fits = text.len() + told.len() <= MOST_LETTERS;
            if fits && (wanted.is_empty() || wanted.iter().any(|own| own == id)) {
                text.push_str(&told);
                ids.push(id.to_owned());
            }
        }
    }
    (!ids.is_empty()).then_some(MergeQuestion { text, ids })
}

/// Each conflict of a file, in words.
fn told_conflicts(file: &ConflictedFile) -> Vec<(&str, String)> {
    let path = &file.path;
    match &file.conflict {
        FileConflict::Whole { id, project, conversation } => {
            let told = match (project, conversation) {
                (None, Some(_)) => "The project deleted the file, and this conversation changed it",
                (Some(_), None) => "This conversation deleted the file, and the project changed it",
                _ => return Vec::new(),
            };
            vec![(id, format!("\n\n## {id}\n\nFile: {path}\n{told}."))]
        }
        FileConflict::Lines(pieces) => {
            let conflicts = pieces.iter().enumerate().filter_map(|(at, piece)| match piece {
                TextPiece::Conflict(own) => {
                    let above = settled(at.checked_sub(1).and_then(|own| pieces.get(own)));
                    let below = settled(pieces.get(at + 1));
                    Some((own.id.as_str(), told_lines(path, own, above, below)))
                }
                TextPiece::Settled(_) => None,
            });
            conflicts.collect()
        }
    }
}

fn settled(piece: Option<&TextPiece>) -> &str {
    match piece {
        Some(TextPiece::Settled(text)) => text,
        _ => "",
    }
}

fn told_lines(path: &str, own: &MergeConflict, above: &str, below: &str) -> String {
    let above: Vec<_> = above.lines().collect();
    let above = above[above.len().saturating_sub(LINES_AROUND)..].join("\n");
    let below = below.lines().take(LINES_AROUND).collect::<Vec<_>>().join("\n");
    let mut told = format!("\n\n## {}\n\nFile: {path}, line {}", own.id, own.line);
    for (name, text) in [
        ("lines above", above.as_str()),
        ("when the copy was made", &own.before),
        ("in the project now", &own.project),
        ("in this conversation", &own.conversation),
        ("lines below", &below),
    ] {
        let _ = write!(told, "\n<{name}>\n{}\n</{name}>", text.trim_end_matches('\n'));
    }
    told
}

#[cfg(test)]
mod tests {
    use super::*;

    fn whole(id: &str, project: Option<u64>) -> ConflictedFile {
        let conflict = FileConflict::Whole { id: id.to_owned(), project, conversation: None };
        ConflictedFile { path: format!("{id}.txt"), conflict }
    }

    #[test]
    fn the_agent_hears_only_what_it_can_answer() {
        let lines = |id: &str, project: String| ConflictedFile {
            path: "a.rs".to_owned(),
            conflict: FileConflict::Lines(vec![
                TextPiece::Settled("far\n".repeat(9) + "near\n"),
                TextPiece::Conflict(MergeConflict {
                    id: id.to_owned(),
                    line: 11,
                    before: "b\n".to_owned(),
                    project,
                    conversation: String::new(),
                }),
            ]),
        };
        let picture = ConflictedFile {
            path: "a.png".to_owned(),
            conflict: FileConflict::Whole {
                id: "p".to_owned(),
                project: Some(1),
                conversation: Some(2),
            },
        };
        let long = lines("long", "x".repeat(MOST_LETTERS));
        let files = [lines("one", "p\n".to_owned()), long, picture.clone(), whole("gone", Some(3))];
        let asked = merge_question(&files, &[]).expect("request");
        assert_eq!(asked.ids, ["one", "gone"]);
        assert!(asked.text.contains("near\n</lines above>\n<when the copy was made>\nb\n"));
        assert_eq!(asked.text.matches("far\n").count(), 7);
        assert_eq!(merge_question(&files, &["gone".to_owned()]).expect("request").ids, ["gone"]);
        assert_eq!(merge_question(&[picture], &[]), None);
    }
}
