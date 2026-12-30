//! Frontmatter of a registry item.

/// Parsed YAML-like frontmatter and the body that follows it.
#[derive(Debug, Clone, Default)]
pub struct Frontmatter {
    /// slug
    pub slug: Option<String>,
    /// version
    pub version: Option<String>,
    /// description
    pub description: Option<String>,
    /// command of a hook
    pub command: Option<String>,
    /// Markdown or text body.
    pub body: String,
}

/// Reads `---` frontmatter. Unknown keys are ignored.
#[must_use]
pub fn parse_frontmatter(text: &str) -> Frontmatter {
    let trimmed = text.trim_start_matches('\u{feff}');
    let Some(rest) = trimmed.strip_prefix("---") else {
        return Frontmatter { body: text.to_owned(), ..Frontmatter::default() };
    };
    let rest = rest.strip_prefix('\n').unwrap_or(rest);
    let Some((head, body)) = rest.split_once("\n---") else {
        return Frontmatter { body: text.to_owned(), ..Frontmatter::default() };
    };
    let mut parsed =
        Frontmatter { body: body.trim_start_matches('\n').to_owned(), ..Frontmatter::default() };
    for line in head.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().trim_matches('"').to_owned();
        match key.trim() {
            "slug" => parsed.slug = Some(value),
            "version" => parsed.version = Some(value),
            "description" => parsed.description = Some(value),
            "command" => parsed.command = Some(value),
            _ => {}
        }
    }
    parsed
}
