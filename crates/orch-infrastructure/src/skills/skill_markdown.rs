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
    let tags = if skill.tags().is_empty() {
        "[]".to_owned()
    } else {
        format!(
            "[{}]",
            skill.tags().iter().map(|tag| format!("\"{tag}\"")).collect::<Vec<_>>().join(", ")
        )
    };
    format!(
        "---\nname: {}\ndescription: {}\ntags: {tags}\n---\n\n{}",
        escape_yaml_scalar(skill.name()),
        escape_yaml_scalar(skill.description()),
        skill.body_markdown()
    )
}

fn escape_yaml_scalar(value: &str) -> String {
    if value.contains(':') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\\\""))
    } else {
        value.to_owned()
    }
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
            name = Some(value.trim().trim_matches('"').to_owned());
        } else if let Some(value) = line.strip_prefix("description:") {
            description = Some(value.trim().trim_matches('"').to_owned());
        } else if let Some(value) = line.strip_prefix("tags:") {
            tags = parse_tags_line(value.trim());
        }
    }
    let name =
        name.ok_or_else(|| PortError::Repository("skill frontmatter missing name".into()))?;
    let description = description.unwrap_or_default();
    Ok(SkillFrontmatter { name, description, tags })
}

fn parse_tags_line(raw: &str) -> Vec<String> {
    let inner = raw.trim();
    if !inner.starts_with('[') {
        return Vec::new();
    }
    let inner = inner.trim_start_matches('[').trim_end_matches(']');
    inner
        .split(',')
        .map(|part| part.trim().trim_matches('"').to_owned())
        .filter(|part| !part.is_empty())
        .collect()
}
