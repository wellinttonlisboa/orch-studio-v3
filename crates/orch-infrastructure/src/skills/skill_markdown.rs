//! SKILL.md frontmatter parsing and serialization.

use orch_application::shared::ports::PortError;
use orch_domain::{Skill, SkillSlug};

/// Parsed frontmatter fields for a skill document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillFrontmatter {
    /// Display name.
    pub name: String,
    /// Short description.
    pub description: String,
    /// Tag list.
    pub tags: Vec<String>,
}

const SKILLS_RELATIVE_ROOT: &str = ".orch-v3/skills";

/// Relative skills root inside a project (for safe path resolution).
pub const SKILLS_RELATIVE_DIR: &str = SKILLS_RELATIVE_ROOT;

/// Splits YAML frontmatter and markdown body.
pub fn parse_skill_markdown(
    slug: &SkillSlug,
    text: &str,
    updated_at_unix_ms: i64,
) -> Result<Skill, PortError> {
    let (frontmatter_raw, body) = split_frontmatter(text)?;
    let meta = parse_frontmatter(&frontmatter_raw)?;
    Skill::restore(slug.clone(), meta.name, meta.description, body, meta.tags, updated_at_unix_ms)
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

fn decode_json_yaml_scalar(raw: &str) -> Result<String, PortError> {
    serde_json::from_str(raw.trim())
        .map_err(|e| PortError::Repository(format!("frontmatter scalar: {e}")))
}

fn decode_json_yaml_tags(raw: &str) -> Result<Vec<String>, PortError> {
    serde_json::from_str(raw.trim())
        .map_err(|e| PortError::Repository(format!("frontmatter tags: {e}")))
}

fn split_frontmatter(text: &str) -> Result<(String, String), PortError> {
    let trimmed = text
        .strip_prefix("---")
        .ok_or_else(|| PortError::Repository("skill markdown missing frontmatter".into()))?;
    let rest = trimmed.trim_start_matches(['\r', '\n']);
    let end = rest
        .find("\n---")
        .ok_or_else(|| PortError::Repository("skill markdown frontmatter not terminated".into()))?;
    let frontmatter_raw = rest[..end].to_owned();
    let body = rest[end + 4..].trim_start_matches(['\r', '\n']).to_owned();
    Ok((frontmatter_raw, body))
}

fn parse_frontmatter(raw: &str) -> Result<SkillFrontmatter, PortError> {
    let mut name = None;
    let mut description = None;
    let mut tags: Vec<String> = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if let Some(value) = line.strip_prefix("name:") {
            name = Some(decode_json_yaml_scalar(value)?);
        } else if let Some(value) = line.strip_prefix("description:") {
            description = Some(decode_json_yaml_scalar(value)?);
        } else if let Some(value) = line.strip_prefix("tags:") {
            tags = decode_json_yaml_tags(value)?;
        }
    }
    let name =
        name.ok_or_else(|| PortError::Repository("skill frontmatter missing name".into()))?;
    let description = description.unwrap_or_default();
    Ok(SkillFrontmatter { name, description, tags })
}

#[cfg(test)]
mod tests {
    use orch_domain::SkillSlug;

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
}
