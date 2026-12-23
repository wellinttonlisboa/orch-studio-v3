//! RAG on-disk layout helpers.

use std::path::{Path, PathBuf};

pub const ORCH_DIR: &str = ".orch-v3";
pub const RAG_DIR: &str = "rag";
pub const CONFIG_FILE: &str = "config.json";
pub const MANIFEST_FILE: &str = "manifest.json";
pub const INDEX_DB: &str = "index.sqlite";
pub const KNOWLEDGE_DIR: &str = "knowledge";

/// `.orch-v3/rag` under a project root.
pub fn rag_dir(project_root: &Path) -> PathBuf {
    project_root.join(ORCH_DIR).join(RAG_DIR)
}

/// SQLite index path.
pub fn index_db_path(project_root: &Path) -> PathBuf {
    rag_dir(project_root).join(INDEX_DB)
}

/// Config JSON path.
pub fn config_path(project_root: &Path) -> PathBuf {
    rag_dir(project_root).join(CONFIG_FILE)
}

/// Content hash manifest path.
pub fn manifest_path(project_root: &Path) -> PathBuf {
    rag_dir(project_root).join(MANIFEST_FILE)
}

/// Knowledge subtree indexed unconditionally.
pub fn knowledge_root(project_root: &Path) -> PathBuf {
    project_root.join(ORCH_DIR).join(KNOWLEDGE_DIR)
}
