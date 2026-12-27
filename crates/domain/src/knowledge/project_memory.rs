//! [`ProjectMemory`] entity.

use super::error::KnowledgeError;
use super::memory_id::MemoryId;
use super::project_memory_record::ProjectMemoryRecord;

/// Durable note or agent memory for a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectMemory {
    id: MemoryId,
    title: String,
    content: String,
    tags: Vec<String>,
    source: String,
    kind: String,
    created_at_unix_ms: i64,
    updated_at_unix_ms: i64,
}

impl ProjectMemory {
    pub fn new(
        id: MemoryId,
        title: impl Into<String>,
        content: impl Into<String>,
        tags: Vec<String>,
        source: impl Into<String>,
        kind: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<Self, KnowledgeError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(title));
        }
        Ok(Self {
            id,
            title,
            content: content.into(),
            tags,
            source: source.into(),
            kind: kind.into(),
            created_at_unix_ms: now_unix_ms,
            updated_at_unix_ms: now_unix_ms,
        })
    }

    pub fn restore(record: ProjectMemoryRecord) -> Result<Self, KnowledgeError> {
        if record.title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(record.title));
        }
        Ok(Self {
            id: record.id,
            title: record.title,
            content: record.content,
            tags: record.tags,
            source: record.source,
            kind: record.kind,
            created_at_unix_ms: record.created_at_unix_ms,
            updated_at_unix_ms: record.updated_at_unix_ms,
        })
    }

    #[must_use]
    pub fn id(&self) -> &MemoryId {
        &self.id
    }

    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    #[must_use]
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    #[must_use]
    pub fn kind(&self) -> &str {
        &self.kind
    }

    #[must_use]
    pub const fn created_at_unix_ms(&self) -> i64 {
        self.created_at_unix_ms
    }

    #[must_use]
    pub const fn updated_at_unix_ms(&self) -> i64 {
        self.updated_at_unix_ms
    }

    pub fn update(
        &mut self,
        title: impl Into<String>,
        content: impl Into<String>,
        tags: Vec<String>,
        source: impl Into<String>,
        kind: impl Into<String>,
        now_unix_ms: i64,
    ) -> Result<(), KnowledgeError> {
        let title = title.into();
        if title.trim().is_empty() {
            return Err(KnowledgeError::InvalidTitle(title));
        }
        self.title = title;
        self.content = content.into();
        self.tags = tags;
        self.source = source.into();
        self.kind = kind.into();
        self.updated_at_unix_ms = now_unix_ms;
        Ok(())
    }

    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}
