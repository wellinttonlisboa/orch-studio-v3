//! SKILL.md frontmatter parsing and serialization.

use application::shared::ports::PortError;
use domain::{Skill, SkillSlug};
use serde::Deserialize;

/// Parsed frontmatter fields for a skill document.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SkillFrontmatter {
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Tag list.
    pub tags: Vec<String>,
}

const SKILLS_RELATIVE_ROOT: &str = ".code/skills";

/// Relative skills root inside a project (for safe path resolution).
pub const SKILLS_RELATIVE_DIR: &str = SKILLS_RELATIVE_ROOT;

/// Splits YAML frontmatter and markdown body.
pub fn parse_skill_markdown(
    slug: &SkillSlug,
    text: &str,
    updated_at_unix_ms: i64,
) -> Result<Skill, PortError> {
    let (header, body) = split_frontmatter(text);
    let mut meta = parse_frontmatter(header);
    if meta.name.trim().is_empty() {
        slug.as_str().clone_into(&mut meta.name);
    }
    Skill::restore(
        slug.clone(),
        meta.name,
        meta.description,
        body.to_owned(),
        meta.tags,
        updated_at_unix_ms,
    )
    .map_err(|e| PortError::Repository(e.to_string()))
}

/// Serializes a skill to SKILL.md contents.
pub fn render_skill_markdown(skill: &Skill) -> String {
    let tags_json = serde_json::to_string(skill.tags()).expect("tags encode as json");
    format!(
        "---\nname: {}\ndescription: {}\ntags: {tags_json}\n---\n\n{}",
        json_yaml_scalar(skill.name()),
        json_yaml_scalar(skill.description()),
        skill.body_markdown()
    )
}

/// JSON-encoded scalar valid as a YAML 1.2 double-quoted flow scalar.
fn json_yaml_scalar(value: &str) -> String {
    serde_json::to_string(value).expect("string encodes as json")
}

/// The header and the body. A text without a whole header is all body.
fn split_frontmatter(text: &str) -> (&str, &str) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    text.strip_prefix("---")
        .and_then(|rest| rest.trim_start_matches(['\r', '\n']).split_once("\n---"))
        .map_or(("", text), |(header, body)| (header, body.trim_start_matches(['\r', '\n'])))
}

/// Skills written by hand or for other tools often have text that is not valid YAML, such as a
/// description with a colon. Then each line is taken as it is.
fn parse_frontmatter(raw: &str) -> SkillFrontmatter {
    serde_yaml_ng::from_str(raw).unwrap_or_else(|_| {
        let line = |key: &str| {
            let found = raw.lines().find_map(|line| line.trim().strip_prefix(key));
            found.map_or_default(|value| value.trim().to_owned())
        };
        SkillFrontmatter { name: line("name:"), description: line("description:"), tags: vec![] }
    })
}

#[cfg(test)]
mod tests {
    use domain::SkillSlug;

    use super::*;

    fn sample_skill() -> Skill {
        let slug = SkillSlug::new("demo-skill").expect("slug");
        Skill::new(
            slug,
            String::from("Name \"quoted\""),
            String::from("Line one\nLine two: with colon \\ backslash"),
            String::from("Body **markdown**"),
            vec![String::from("tag,comma"), String::from("quote\"inside"), String::from("plain")],
            42,
        )
        .expect("skill")
    }

    #[test]
    fn round_trip_preserves_special_characters() {
        let skill = sample_skill();
        let markdown = render_skill_markdown(&skill);
        let parsed = parse_skill_markdown(skill.slug(), &markdown, 99).expect("parse");
        assert_eq!(parsed.name(), skill.name());
        assert_eq!(parsed.description(), skill.description());
        assert_eq!(parsed.body_markdown(), skill.body_markdown());
        assert_eq!(parsed.tags(), skill.tags());
    }

    #[test]
    fn round_trip_empty_tags_and_multiline_description() {
        let slug = SkillSlug::new("empty-tags").expect("slug");
        let skill = Skill::new(
            slug.clone(),
            String::from("T"),
            String::from("multi\nline"),
            String::new(),
            vec![],
            0,
        )
        .expect("skill");
        let markdown = render_skill_markdown(&skill);
        let parsed = parse_skill_markdown(&slug, &markdown, 0).expect("parse");
        assert_eq!(parsed.tags().len(), 0);
        assert_eq!(parsed.description(), "multi\nline");
    }

    #[test]
    fn skills_written_for_other_tools_are_read() {
        let slug = SkillSlug::new("review").expect("slug");
        let read = |text: &str| parse_skill_markdown(&slug, text, 0).expect("parse");
        let plain =
            read("---\nname: Review\ndescription: >\n  Two\n  lines\nlicense: MIT\n---\nBody");
        assert_eq!((plain.name(), plain.description().trim()), ("Review", "Two lines"));
        let not_yaml = read("---\ndescription: Use when: asked\n---\nBody");
        assert_eq!((not_yaml.name(), not_yaml.description()), ("review", "Use when: asked"));
    }

    #[test]
    fn a_skill_without_a_whole_header_is_all_text() {
        let slug = SkillSlug::new("notes").expect("slug");
        for text in ["# Notes\nBody", "---\nname: Notes\nBody", ""] {
            let skill = parse_skill_markdown(&slug, text, 0).expect("parse");
            assert_eq!((skill.name(), skill.body_markdown()), ("notes", text));
        }
    }

    #[test]
    fn a_mark_of_the_encoding_does_not_hide_the_header() {
        let slug = SkillSlug::new("notes").expect("slug");
        let text = "\u{feff}---\nname: Notes\n---\nBody";
        let skill = parse_skill_markdown(&slug, text, 0).expect("parse");
        assert_eq!((skill.name(), skill.body_markdown()), ("Notes", "Body"));
    }
}
