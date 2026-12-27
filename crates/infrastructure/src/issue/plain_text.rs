//! [`plain_text`].

/// Tags that end a line.
const BREAKS: [&str; 14] =
    ["br", "p", "div", "li", "tr", "h1", "h2", "h3", "h4", "h5", "h6", "pre", "ul", "ol"];

/// Text of a description that some trackers keep as a page. One that has no tags stays as it is.
pub(super) fn plain_text(raw: &str) -> String {
    let raw = raw.replace("\r\n", "\n");
    let is_page = ["<p", "<br", "<div", "<ul", "<ol", "<h", "<table", "<span"]
        .iter()
        .any(|tag| raw.to_ascii_lowercase().contains(tag));
    if !is_page {
        return raw.trim().to_owned();
    }
    let mut text = String::with_capacity(raw.len());
    // In a page the lines of the source mean nothing.
    let mut rest = raw.as_str();
    while let Some(start) = rest.find('<') {
        push_words(&mut text, &rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('>') else {
            // Not a tag: somebody wrote the sign.
            push_words(&mut text, &rest[start..]);
            rest = "";
            break;
        };
        push_tag(&mut text, &after[..end]);
        rest = &after[end + 1..];
    }
    push_words(&mut text, rest);
    tidy(&decoded(&text))
}

fn push_words(text: &mut String, words: &str) {
    for c in words.chars() {
        let blank = c.is_whitespace() && c != '\u{a0}';
        if !blank {
            text.push(c);
        } else if !text.ends_with([' ', '\n']) {
            text.push(' ');
        }
    }
}

fn push_tag(text: &mut String, tag: &str) {
    let closes = tag.starts_with('/');
    let name: String =
        tag.trim_start_matches('/').chars().take_while(char::is_ascii_alphanumeric).collect();
    let name = name.to_ascii_lowercase();
    if name == "li" && !closes {
        text.push_str("\n- ");
    } else if name == "td" && closes {
        text.push(' ');
    } else if BREAKS.contains(&name.as_str()) {
        text.push('\n');
    }
}

fn decoded(text: &str) -> String {
    // The sign of the entities comes last, so that what a person wrote is not read twice.
    [
        ("&nbsp;", " "),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&amp;", "&"),
    ]
    .iter()
    .fold(text.to_owned(), |text, (entity, own)| text.replace(entity, own))
}

/// At most one empty line in a row, and no blanks around lines.
fn tidy(text: &str) -> String {
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim) {
        let repeated = line.is_empty() && lines.last().is_none_or(|last| last.is_empty());
        if !repeated {
            lines.push(line);
        }
    }
    lines.join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::plain_text;

    #[test]
    fn a_page_becomes_text() {
        let page = "<p>First &amp; last&nbsp;<b>page</b>\n is cut</p><ul><li>one</li><li>a &lt; b</li></ul><p>end<br/>now</p>";
        assert_eq!(plain_text(page), "First & last page is cut\n\n- one\n\n- a < b\n\nend\nnow");
    }

    #[test]
    fn a_text_stays_as_it_was_written() {
        let text = "h2. Steps\r\n\r\n* one\r\n  * a < b &amp; c";
        assert_eq!(plain_text(text), "h2. Steps\n\n* one\n  * a < b &amp; c");
    }
}
