//! [`end_of_log`].

const LINES: usize = 200;
const CHARS: usize = 20_000;

/// The last lines of the log of a job, without colors and the marks of its sections.
pub(super) fn end_of_log(raw: &str) -> String {
    let clean: Vec<_> = raw.lines().map(clean).filter(|own| !own.trim().is_empty()).collect();
    let end = clean[clean.len().saturating_sub(LINES)..].join("\n");
    let skip = end.chars().count().saturating_sub(CHARS);
    end.chars().skip(skip).collect()
}

fn clean(line: &str) -> String {
    let mut text = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(own) = chars.next() {
        if own == '\u{1b}' {
            if chars.next_if_eq(&'[').is_some() {
                // Ends in a letter.
                while chars.next().is_some_and(|own| !own.is_ascii_alphabetic()) {}
            }
        } else if own == '\r' {
            // What comes next is written over this.
            if chars.peek().is_some() {
                text.clear();
            }
        } else if !own.is_control() || own == '\t' {
            text.push(own);
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_words_of_the_end_stay() {
        let raw = "section_start:1700000000:script\r\u{1b}[0K$ npm test\n\u{1b}[31;1mFAIL\u{1b}[0m a.ts\r\n\n";
        assert_eq!(end_of_log(raw), "$ npm test\nFAIL a.ts");
        let long = (0..500).map(|own| own.to_string()).collect::<Vec<_>>().join("\n");
        assert!(end_of_log(&long).starts_with("300\n"));
        assert_eq!(end_of_log(&"á".repeat(30_000)).chars().count(), CHARS);
    }
}
