//! [`Skill`] project skill document.

use super::error::SkillError;
use super::skill_origin::SkillOrigin;
use super::skill_place::SkillPlace;
use super::skill_slug::SkillSlug;

/// Markdown skill in a `<slug>/SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    slug: SkillSlug,
    name: String,
    description: String,
    body_markdown: String,
    tags: Vec<String>,
    updated_at_unix_ms: i64,
    origin: SkillOrigin,
    place: Option<SkillPlace>,
    of_computer: bool,
}

impl Skill {
    /// Creates a new or updated skill.
    pub fn new(
        slug: SkillSlug,
        name: impl Into<String>,
        description: impl Into<String>,
        body_markdown: impl Into<String>,
        tags: Vec<String>,
        updated_at_unix_ms: i64,
    ) -> Result<Self, SkillError> {
        let name = name.into();
        if name.trim().is_empty() {
            return Err(SkillError::InvalidName(name));
        }
        Ok(Self {
            slug,
            name,
            description: description.into(),
            body_markdown: body_markdown.into(),
            tags,
            updated_at_unix_ms,
            origin: SkillOrigin::default(),
            place: None,
            of_computer: false,
        })
    }

    /// The same skill, found at `place`, in a folder of `origin`.
    #[must_use]
    pub fn found_in(self, origin: SkillOrigin, place: SkillPlace) -> Self {
        Self { origin, place: Some(place), ..self }
    }

    /// The same skill, as one of this computer, which every project sees.
    #[must_use]
    pub fn of_computer(self) -> Self {
        Self { of_computer: true, ..self }
    }

    /// Whether it is of this computer, and not of one project.
    #[must_use]
    pub const fn is_of_computer(&self) -> bool {
        self.of_computer
    }

    /// Where it is. Nothing before it was kept.
    #[must_use]
    pub const fn place(&self) -> Option<&SkillPlace> {
        self.place.as_ref()
    }

    /// `body`, which is of this skill, as an agent gets it: with its name, and where the files
    /// that it mentions are.
    #[must_use]
    pub fn told(&self, body: &str) -> String {
        let name = self.slug.as_str();
        let more = self.place.as_ref().filter(|place| place.has_more).map_or_default(|place| {
            format!("\n\nThe other files of this skill are in {}", place.folder)
        });
        format!("<skill name=\"{name}\">\n{body}{more}\n</skill>")
    }

    /// Whose folder it is in.
    #[must_use]
    pub const fn origin(&self) -> SkillOrigin {
        self.origin
    }

    /// Restores a persisted skill.
    pub fn restore(
        slug: SkillSlug,
        name: String,
        description: String,
        body_markdown: String,
        tags: Vec<String>,
        updated_at_unix_ms: i64,
    ) -> Result<Self, SkillError> {
        Self::new(slug, name, description, body_markdown, tags, updated_at_unix_ms)
    }

    #[must_use]
    /// Returns `slug`.
    pub fn slug(&self) -> &SkillSlug {
        &self.slug
    }

    #[must_use]
    /// Returns `name`.
    pub fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    /// Returns `description`.
    pub fn description(&self) -> &str {
        &self.description
    }

    #[must_use]
    /// Returns `body_markdown`.
    pub fn body_markdown(&self) -> &str {
        &self.body_markdown
    }

    #[must_use]
    /// Returns `tags`.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    #[must_use]
    /// Returns `updated_at_unix_ms`.
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }
}
