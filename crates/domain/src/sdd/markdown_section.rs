//! Sections of a Markdown document.

/// A heading and what comes below it, until the next heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct MarkdownSection<'a> {
    pub(super) title: &'a str,
    pub(super) body: String,
}

/// Divides a document by its headings. A `#` inside a code block is not one.
pub(super) fn markdown_sections(content: &str) -> Vec<MarkdownSection<'_>> {
    let mut sections = Vec::new();
    let (mut title, mut lines, mut in_code) = ("", Vec::new(), false);
    for line in content.lines() {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
        }
        if !in_code && line.starts_with('#') {
            sections.push(MarkdownSection { title, body: lines.join("\n") });
            title = line.trim_start_matches('#').trim();
            lines.clear();
        } else {
            lines.push(line);
        }
    }
    sections.push(MarkdownSection { title, body: lines.join("\n") });
    sections
}
