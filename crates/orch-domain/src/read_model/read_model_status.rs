//! [`ReadModelStatus`] aggregates index metadata.

/// Derived SQLite workspace index statistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadModelStatus {
    schema_version: u32,
    last_rebuilt_unix_ms: Option<i64>,
    project_count: u64,
    card_count: u64,
    sprint_count: u64,
    knowledge_count: u64,
    skill_count: u64,
}

impl ReadModelStatus {
    /// Current v3 schema version for the global workspace index.
    pub const CURRENT_SCHEMA_VERSION: u32 = 1;

    /// Builds a status snapshot.
    pub const fn new(
        schema_version: u32,
        last_rebuilt_unix_ms: Option<i64>,
        project_count: u64,
        card_count: u64,
        sprint_count: u64,
        knowledge_count: u64,
        skill_count: u64,
    ) -> Self {
        Self {
            schema_version,
            last_rebuilt_unix_ms,
            project_count,
            card_count,
            sprint_count,
            knowledge_count,
            skill_count,
        }
    }

    /// Indexed schema version (v3 read model only).
    #[must_use]
    pub const fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Unix ms when the index was last fully rebuilt, if ever.
    #[must_use]
    pub const fn last_rebuilt_unix_ms(&self) -> Option<i64> {
        self.last_rebuilt_unix_ms
    }

    /// Number of projects represented in the index.
    #[must_use]
    pub const fn project_count(&self) -> u64 {
        self.project_count
    }

    /// Indexed card rows.
    #[must_use]
    pub const fn card_count(&self) -> u64 {
        self.card_count
    }

    /// Indexed sprint rows.
    #[must_use]
    pub const fn sprint_count(&self) -> u64 {
        self.sprint_count
    }

    /// Indexed knowledge rows.
    #[must_use]
    pub const fn knowledge_count(&self) -> u64 {
        self.knowledge_count
    }

    /// Indexed skill rows.
    #[must_use]
    pub const fn skill_count(&self) -> u64 {
        self.skill_count
    }
}
