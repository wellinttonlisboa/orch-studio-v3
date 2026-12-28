//! Takes the text out of documents that are not text.

mod pdf;
mod word;

pub(super) use pdf::text_of_pdf;
pub(super) use word::text_of_word;

/// A text that somebody wrote is no title and no code by accident.
fn plain(line: &str) -> String {
    let own = line.split_whitespace().collect::<Vec<_>>().join(" ");
    if own.starts_with('#') || own.starts_with("```") { format!("\\{own}") } else { own }
}
