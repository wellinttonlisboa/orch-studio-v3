//! Serde schemas for RAG persistence.

use serde::{Deserialize, Serialize};

/// On-disk RAG configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct StoredRagConfig {
    pub enabled: bool,
    pub chunk_size: u32,
    pub chunk_overlap: u32,
    pub include_globs: Vec<String>,
    pub exclude_globs: Vec<String>,
}

/// Manifest mapping relative paths to content hashes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct RagManifest {
    pub entries: Vec<RagManifestEntry>,
}

/// One manifest row.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct RagManifestEntry {
    pub path: String,
    pub sha256: String,
}

/// Index metadata persisted alongside SQLite.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub(crate) struct RagIndexMeta {
    pub document_count: u32,
    pub chunk_count: u32,
    pub last_indexed_at_unix_ms: Option<i64>,
    pub last_error: Option<String>,
}
