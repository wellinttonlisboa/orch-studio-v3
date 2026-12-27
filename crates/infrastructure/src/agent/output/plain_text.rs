//! CLIs that only write text for a person.

use domain::AgentOutputChange;

use super::AgentOutputReader;
use super::json::Numbering;

/// Shows each paragraph as a message. Usage and actions stay unknown.
#[derive(Default)]
pub struct PlainTextReader {
    numbers: Numbering,
    paragraph: Option<String>,
    whole: String,
}

impl AgentOutputReader for PlainTextReader {
    fn read(&mut self, line: &str) -> Vec<AgentOutputChange> {
        let line = without_colors(line);
        let line = line.trim_end();
        self.whole.push_str(line);
        self.whole.push('\n');
        if line.is_empty() {
            self.paragraph = None;
            return Vec::new();
        }
        let begins = self.paragraph.is_none();
        let id = self.paragraph.get_or_insert_with(|| self.numbers.next("text")).clone();
        let text = if begins { line.to_owned() } else { format!("\n{line}") };
        vec![AgentOutputChange::Appended { id, reasoning: false, text }]
    }

    fn end(&mut self) -> Vec<AgentOutputChange> {
        vec![AgentOutputChange::Answer(std::mem::take(&mut self.whole))]
    }
}

/// Removes the escape sequences that color a terminal or move its cursor.
fn without_colors(line: &str) -> String {
    let mut plain = String::with_capacity(line.len());
    let mut rest = line.chars();
    while let Some(own) = rest.next() {
        if own != '\u{1b}' {
            if own != '\r' {
                plain.push(own);
            }
            continue;
        }
        if rest.next() == Some('[') {
            // It ends with a letter, or with one of `@` to `~`.
            rest.by_ref().find(|own| ('@'..='~').contains(own));
        }
    }
    plain
}
