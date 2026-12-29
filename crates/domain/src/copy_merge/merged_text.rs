//! [`merged_text`].

use super::merge_work::MergeWork;
use super::text_piece::TextPiece;

/// The file with every conflict as it was decided. None while one is open.
#[must_use]
pub fn merged_text(pieces: &[TextPiece], work: &MergeWork) -> Option<String> {
    let lines = pieces.iter().map(|piece| match piece {
        TextPiece::Settled(text) => Some(text.clone()),
        TextPiece::Conflict(own) => work.answer(&own.id).map(|answer| answer.lines(own)),
    });
    lines.collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MergeAnswer, MergeChoice, MergeConflict, MergeSide};

    #[test]
    fn a_file_is_whole_when_everything_was_decided() {
        let conflict = MergeConflict {
            id: "c".to_owned(),
            line: 2,
            before: "b\n".to_owned(),
            project: "p\n".to_owned(),
            conversation: "c\n".to_owned(),
        };
        let settled = |text: &str| TextPiece::Settled(text.to_owned());
        let pieces = [settled("a\n"), TextPiece::Conflict(conflict), settled("d\n")];
        let mut work = MergeWork::default();
        assert_eq!(merged_text(&pieces, &work), None);
        for (answer, text) in [
            (MergeAnswer::Side(MergeSide::Project), "a\np\nd\n"),
            (MergeAnswer::Side(MergeSide::Conversation), "a\nc\nd\n"),
            (MergeAnswer::Both, "a\np\nc\nd\n"),
            (MergeAnswer::Text("x".to_owned()), "a\nx\nd\n"),
            (MergeAnswer::Text(String::new()), "a\nd\n"),
        ] {
            work.choices.insert("c".to_owned(), MergeChoice::Own(answer));
            assert_eq!(merged_text(&pieces, &work).as_deref(), Some(text));
        }
    }
}
