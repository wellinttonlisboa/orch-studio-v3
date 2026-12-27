//! [`split_document`].

/// Longest part, in characters. A few of them fit beside a message.
const LONGEST: usize = 1_200;

/// Splits a document into parts that can be read alone, each with the titles above it. Code fences
/// stay whole while they fit.
#[must_use]
pub fn split_document(text: &str) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    let mut titles: Vec<(usize, String)> = Vec::new();
    let mut body = String::new();
    let mut in_code = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        }
        if let Some((level, title)) = title_of(line).filter(|_| !in_code) {
            close(&mut parts, &titles, &mut body);
            titles.retain(|(own, _)| *own < level);
            titles.push((level, title.to_owned()));
        } else {
            body.push_str(line);
            body.push('\n');
        }
    }
    close(&mut parts, &titles, &mut body);
    parts
}

fn title_of(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|own| *own == '#').count();
    let title = line.get(level..)?.strip_prefix(' ')?.trim().trim_end_matches('#').trim();
    ((1..=6).contains(&level) && !title.is_empty()).then_some((level, title))
}

fn close(parts: &mut Vec<(String, String)>, titles: &[(usize, String)], body: &mut String) {
    let text = std::mem::take(body);
    let heading = titles.iter().map(|(_, own)| own.as_str()).collect::<Vec<_>>().join(" › ");
    parts.extend(pieces(text.trim()).into_iter().map(|own| (heading.clone(), own)));
}

/// Whole paragraphs together, up to the longest part.
fn pieces(text: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for paragraph in text.split("\n\n").filter(|own| !own.trim().is_empty()) {
        for piece in cut(paragraph) {
            match all.last_mut() {
                Some(last) if last.chars().count() + piece.chars().count() < LONGEST => {
                    last.push_str("\n\n");
                    last.push_str(&piece);
                }
                _ => all.push(piece),
            }
        }
    }
    all
}

/// A paragraph that is too long, between its words.
fn cut(paragraph: &str) -> Vec<String> {
    if paragraph.chars().count() <= LONGEST {
        return vec![paragraph.to_owned()];
    }
    let mut all = vec![String::new()];
    for word in paragraph.split_inclusive(char::is_whitespace) {
        // One without spaces, such as a picture inside of the text, says nothing.
        let word: String = word.chars().take(LONGEST / 2).collect();
        let last = all.last().map_or(0, |own| own.chars().count());
        if last + word.chars().count() > LONGEST {
            all.push(String::new());
        }
        if let Some(last) = all.last_mut() {
            last.push_str(&word);
        }
    }
    all.into_iter().map(|own| own.trim().to_owned()).filter(|own| !own.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::{LONGEST, split_document};

    #[test]
    fn each_part_has_the_titles_above_it() {
        let text = "Intro\n\n# Payments\n\n## Refunds\n90 days.\n\n```\n# not a title\n```\n## Fees\n2%\n# Other\n\nx";
        let parts = split_document(text);
        let titles: Vec<_> = parts.iter().map(|(title, _)| title.as_str()).collect();
        assert_eq!(titles, ["", "Payments › Refunds", "Payments › Fees", "Other"]);
        assert!(parts[1].1.contains("# not a title"));
    }

    #[test]
    fn long_texts_are_cut_between_words() {
        let parts = split_document(&"ação ".repeat(1_000));
        assert!(parts.len() > 3);
        assert!(parts.iter().all(|(_, own)| own.chars().count() <= LONGEST));
        assert!(parts.iter().all(|(_, own)| own.starts_with("ação") && own.ends_with("ação")));
        assert!(split_document("").is_empty());
    }
}
