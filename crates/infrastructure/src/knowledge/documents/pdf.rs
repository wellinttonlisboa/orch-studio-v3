//! [`text_of_pdf`].

use std::fmt::Write as _;

use super::plain;

/// The text of each page, with its number as a title. None when it is only pictures, has a
/// password, or cannot be read.
pub fn text_of_pdf(bytes: &[u8]) -> Option<String> {
    let pages = pdf_extract::extract_text_from_mem_by_pages(bytes).ok()?;
    let mut all = String::new();
    for (place, page) in pages.iter().enumerate() {
        let text = paragraphs(page);
        if !text.is_empty() {
            let _ = write!(all, "# p. {}\n\n{text}\n\n", place + 1);
        }
    }
    (!all.is_empty()).then_some(all)
}

/// Two letters drawn as one are two letters for who searches.
fn apart(page: &str) -> String {
    let mut all = page.to_owned();
    for (one, two) in [("ﬀ", "ff"), ("ﬁ", "fi"), ("ﬂ", "fl"), ("ﬃ", "ffi"), ("ﬄ", "ffl")]
    {
        if all.contains(one) {
            all = all.replace(one, two);
        }
    }
    all
}

/// Lines end where the paper does. Together they are found by what they say.
fn paragraphs(page: &str) -> String {
    let mut all = String::new();
    let mut ended = true;
    for line in apart(page).lines().map(plain) {
        if line.is_empty() {
            ended = true;
            continue;
        }
        let goes_on = line.chars().next().is_some_and(char::is_lowercase);
        if !all.is_empty() && ended {
            all.push_str("\n\n");
        } else if goes_on && all.ends_with('-') {
            all.pop();
        } else if !all.is_empty() {
            all.push(' ');
        }
        all.push_str(&line);
        ended = false;
    }
    all
}

#[cfg(test)]
mod tests {
    use super::paragraphs;

    #[test]
    fn lines_of_the_same_paragraph_come_together() {
        let page = "The ﬁrst refund is ac-\ncepted for 90\ndays.\n\n\n# 1 reason\n";
        assert_eq!(paragraphs(page), "The first refund is accepted for 90 days.\n\n\\# 1 reason");
    }
}
