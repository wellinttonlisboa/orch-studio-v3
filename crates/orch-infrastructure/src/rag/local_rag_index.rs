//! SQLite FTS5 [`RagIndexPort`] adapter.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use orch_application::project::ports::ProjectRepository;
use orch_application::rag::ports::{RagIndexPort, RagRepository};
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectId, RagSearchHit, RagSourceKind};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

use super::chunking::chunk_text;
use super::glob_filter::GlobFilter;
use super::rag_paths::{ORCH_DIR, index_db_path, knowledge_root, manifest_path, rag_dir};
use super::rag_stored_schema::{RagIndexMeta, RagManifest, RagManifestEntry};

/// Indexes project knowledge and glob-selected files into FTS5.
pub struct LocalRagIndex {
    projects: Arc<dyn ProjectRepository>,
    rag_config: Arc<dyn RagRepository>,
}

impl LocalRagIndex {
    /// Creates the adapter.
    #[must_use]
    pub fn new(projects: Arc<dyn ProjectRepository>, rag_config: Arc<dyn RagRepository>) -> Self {
        Self { projects, rag_config }
    }

    async fn project_root(&self, project_id: &ProjectId) -> Result<PathBuf, PortError> {
        let project = self
            .projects
            .find_by_id(project_id)
            .await?
            .ok_or_else(|| PortError::Repository("project not found".into()))?;
        Ok(PathBuf::from(project.path().as_str()))
    }
}

#[async_trait::async_trait]
impl RagIndexPort for LocalRagIndex {
    async fn reindex_project(&self, project_id: &ProjectId) -> Result<(), PortError> {
        let root = self.project_root(project_id).await?;
        let config = self.rag_config.get_config(project_id).await?;
        let root_clone = root.clone();
        tokio::task::spawn_blocking(move || reindex_blocking(&root_clone, &config))
            .await
            .map_err(|e| PortError::Repository(format!("reindex join: {e}")))?
    }

    async fn search_project(
        &self,
        project_id: &ProjectId,
        query: &str,
        limit: u32,
    ) -> Result<Vec<RagSearchHit>, PortError> {
        let root = self.project_root(project_id).await?;
        let fts_query = escape_fts_query(query);
        let limit_i64 = i64::from(limit);
        let root_clone = root.clone();
        tokio::task::spawn_blocking(move || search_blocking(&root_clone, &fts_query, limit_i64))
            .await
            .map_err(|e| PortError::Repository(format!("search join: {e}")))?
    }
}

pub fn read_index_meta(root: &Path) -> Result<RagIndexMeta, PortError> {
    let path = rag_dir(root).join("index_meta.json");
    if !path.exists() {
        return Ok(RagIndexMeta::default());
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
    serde_json::from_slice(&bytes)
        .map_err(|e| PortError::Repository(format!("parse index meta: {e}")))
}

fn write_index_meta(root: &Path, meta: &RagIndexMeta) -> Result<(), PortError> {
    let dir = rag_dir(root);
    std::fs::create_dir_all(&dir)
        .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", dir.display())))?;
    let path = dir.join("index_meta.json");
    let bytes = serde_json::to_vec_pretty(meta)
        .map_err(|e| PortError::Repository(format!("encode index meta: {e}")))?;
    std::fs::write(path, bytes).map_err(|e| PortError::Repository(format!("write index meta: {e}")))
}

fn load_manifest(root: &Path) -> Result<RagManifest, PortError> {
    let path = manifest_path(root);
    if !path.exists() {
        return Ok(RagManifest::default());
    }
    let bytes = std::fs::read(&path)
        .map_err(|e| PortError::Repository(format!("read {}: {e}", path.display())))?;
    serde_json::from_slice(&bytes)
        .map_err(|e| PortError::Repository(format!("parse manifest: {e}")))
}

fn save_manifest(root: &Path, manifest: &RagManifest) -> Result<(), PortError> {
    let path = manifest_path(root);
    let bytes = serde_json::to_vec_pretty(manifest)
        .map_err(|e| PortError::Repository(format!("encode manifest: {e}")))?;
    std::fs::write(&path, bytes)
        .map_err(|e| PortError::Repository(format!("write {}: {e}", path.display())))
}

fn hash_bytes(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    format!("{digest:x}")
}

fn ensure_index_db(path: &Path) -> Result<Connection, PortError> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| PortError::Repository(format!("mkdir {}: {e}", parent.display())))?;
    }
    let conn = Connection::open(path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", path.display())))?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT);
         CREATE VIRTUAL TABLE IF NOT EXISTS chunks USING fts5(
            source_path UNINDEXED,
            source_kind UNINDEXED,
            chunk_index UNINDEXED,
            body,
            tokenize='porter'
         );",
    )
    .map_err(|e| PortError::Repository(format!("init fts schema: {e}")))?;
    Ok(conn)
}

fn collect_files(
    root: &Path,
    config: &orch_domain::RagConfig,
) -> Result<Vec<(String, RagSourceKind)>, PortError> {
    let mut out = Vec::new();
    collect_tree(
        &knowledge_root(root),
        root,
        RagSourceKind::Knowledge,
        &GlobFilter::build(&["**/*".to_owned()], &[])?,
        &mut out,
    )?;
    let filter = GlobFilter::build(config.include_globs(), config.exclude_globs())?;
    walk_project_files(root, &filter, &mut out)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.dedup_by(|a, b| a.0 == b.0);
    Ok(out)
}

fn collect_tree(
    dir: &Path,
    project_root: &Path,
    kind: RagSourceKind,
    filter: &GlobFilter,
    out: &mut Vec<(String, RagSourceKind)>,
) -> Result<(), PortError> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)
        .map_err(|e| PortError::Repository(format!("read dir {}: {e}", dir.display())))?
    {
        let entry = entry
            .map_err(|e| PortError::Repository(format!("dir entry {}: {e}", dir.display())))?;
        let path = entry.path();
        if path.is_dir() {
            collect_tree(&path, project_root, kind, filter, out)?;
        } else if path.is_file() {
            let rel = path
                .strip_prefix(project_root)
                .map_err(|e| PortError::Repository(e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            if filter.matches(&rel) {
                out.push((rel, kind));
            }
        }
    }
    Ok(())
}

fn walk_project_files(
    root: &Path,
    filter: &GlobFilter,
    out: &mut Vec<(String, RagSourceKind)>,
) -> Result<(), PortError> {
    walk_recursive(root, root, filter, out)
}

fn walk_recursive(
    root: &Path,
    current: &Path,
    filter: &GlobFilter,
    out: &mut Vec<(String, RagSourceKind)>,
) -> Result<(), PortError> {
    for entry in std::fs::read_dir(current)
        .map_err(|e| PortError::Repository(format!("read dir {}: {e}", current.display())))?
    {
        let entry = entry
            .map_err(|e| PortError::Repository(format!("dir entry {}: {e}", current.display())))?;
        let path = entry.path();
        let rel = path
            .strip_prefix(root)
            .map_err(|e| PortError::Repository(e.to_string()))?
            .to_string_lossy()
            .replace('\\', "/");
        if rel.starts_with(&format!("{ORCH_DIR}/")) {
            continue;
        }
        if path.is_dir() {
            walk_recursive(root, &path, filter, out)?;
        } else if path.is_file() && filter.matches(&rel) {
            out.push((rel, RagSourceKind::ProjectFile));
        }
    }
    Ok(())
}

fn reindex_blocking(root: &Path, config: &orch_domain::RagConfig) -> Result<(), PortError> {
    let now_ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| PortError::Repository(e.to_string()))?
        .as_millis();
    let now_ms = i64::try_from(now_ms).unwrap_or(i64::MAX);

    let meta_result: Result<(), PortError> = (|| {
        let old_manifest = load_manifest(root)?;
        let old_hashes: HashMap<String, String> =
            old_manifest.entries.into_iter().map(|e| (e.path, e.sha256)).collect();

        let files = collect_files(root, config)?;
        let current_paths: HashSet<String> = files.iter().map(|(p, _)| p.clone()).collect();
        let manifest_paths: HashSet<String> = old_hashes.keys().cloned().collect();
        let paths_match_manifest = current_paths == manifest_paths;
        let unchanged_hashes = files.iter().all(|(rel, _)| {
            let abs = root.join(rel);
            let Ok(bytes) = std::fs::read(&abs) else {
                return false;
            };
            let hash = hash_bytes(&bytes);
            old_hashes.get(rel) == Some(&hash)
        });
        if unchanged_hashes
            && paths_match_manifest
            && !files.is_empty()
            && index_db_path(root).exists()
        {
            let conn = Connection::open(index_db_path(root))
                .map_err(|e| PortError::Repository(format!("open fts: {e}")))?;
            let indexed_paths = indexed_source_paths(&conn)?;
            if indexed_paths == current_paths {
                let meta = read_index_meta(root)?;
                if meta.last_error.is_none() {
                    return Ok(());
                }
            }
        }

        let mut to_index = Vec::new();
        let mut new_hashes = HashMap::new();
        for (rel, kind) in &files {
            let abs = root.join(rel);
            let bytes = std::fs::read(&abs)
                .map_err(|e| PortError::Repository(format!("read {}: {e}", abs.display())))?;
            let hash = hash_bytes(&bytes);
            new_hashes.insert(rel.clone(), hash);
            to_index.push((rel.clone(), *kind, bytes));
        }

        let db_path = index_db_path(root);
        let conn = ensure_index_db(&db_path)?;
        conn.execute("DELETE FROM chunks", [])
            .map_err(|e| PortError::Repository(format!("clear fts: {e}")))?;

        let mut chunk_count = 0u32;
        let mut document_count = 0u32;

        for (rel, kind, bytes) in &to_index {
            if let Ok(text) = std::str::from_utf8(bytes) {
                document_count = document_count.saturating_add(1);
                let chunks = chunk_text(text, config.chunk_size(), config.chunk_overlap());
                for (idx, piece) in chunks.into_iter().enumerate() {
                    let chunk_index = u32::try_from(idx).unwrap_or(u32::MAX);
                    conn.execute(
                        "INSERT INTO chunks(source_path, source_kind, chunk_index, body) VALUES (?1, ?2, ?3, ?4)",
                        params![rel, kind.as_str(), chunk_index, piece],
                    )
                    .map_err(|e| PortError::Repository(format!("insert chunk: {e}")))?;
                    chunk_count = chunk_count.saturating_add(1);
                }
            }
        }

        let manifest = RagManifest {
            entries: new_hashes
                .into_iter()
                .map(|(path, sha256)| RagManifestEntry { path, sha256 })
                .collect(),
        };
        save_manifest(root, &manifest)?;

        let meta = RagIndexMeta {
            document_count,
            chunk_count,
            last_indexed_at_unix_ms: Some(now_ms),
            last_error: None,
        };
        write_index_meta(root, &meta)?;
        Ok(())
    })();

    if let Err(err) = &meta_result {
        let _ = write_index_meta(
            root,
            &RagIndexMeta {
                document_count: 0,
                chunk_count: 0,
                last_indexed_at_unix_ms: None,
                last_error: Some(err.to_string()),
            },
        );
    }
    meta_result
}

fn search_blocking(
    root: &Path,
    fts_query: &str,
    limit: i64,
) -> Result<Vec<RagSearchHit>, PortError> {
    let db_path = index_db_path(root);
    if !db_path.exists() {
        return Ok(vec![]);
    }
    let conn = Connection::open(&db_path)
        .map_err(|e| PortError::Repository(format!("open sqlite {}: {e}", db_path.display())))?;
    let mut stmt = conn
        .prepare(
            "SELECT source_path, source_kind, chunk_index,
                    snippet(chunks, 3, '', '', '…', 32) AS snip,
                    bm25(chunks) AS rank
             FROM chunks WHERE chunks MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )
        .map_err(|e| PortError::Repository(format!("prepare search: {e}")))?;

    let rows = stmt
        .query_map(params![fts_query, limit], |row| {
            let source_path: String = row.get(0)?;
            let source_kind_raw: String = row.get(1)?;
            let chunk_index: i64 = row.get(2)?;
            let snippet: String = row.get(3)?;
            let rank: f64 = row.get(4)?;
            Ok((source_path, source_kind_raw, chunk_index, snippet, rank))
        })
        .map_err(|e| PortError::Repository(format!("search: {e}")))?;

    let mut hits = Vec::new();
    for row in rows {
        let (source_path, source_kind_raw, chunk_index, snippet, rank) =
            row.map_err(|e| PortError::Repository(format!("search row: {e}")))?;
        let source_kind =
            RagSourceKind::from_str_token(&source_kind_raw).unwrap_or(RagSourceKind::ProjectFile);
        let chunk_index = u32::try_from(chunk_index).unwrap_or(0);
        let score = -rank;
        hits.push(RagSearchHit::new(source_path, source_kind, snippet, score, chunk_index));
    }
    Ok(hits)
}

fn indexed_source_paths(conn: &Connection) -> Result<HashSet<String>, PortError> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT source_path FROM chunks")
        .map_err(|e| PortError::Repository(format!("prepare paths: {e}")))?;
    let rows = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(|e| PortError::Repository(format!("query paths: {e}")))?;
    let mut out = HashSet::new();
    for row in rows {
        out.insert(row.map_err(|e| PortError::Repository(format!("path row: {e}")))?);
    }
    Ok(out)
}

fn escape_fts_query(raw: &str) -> String {
    raw.split_whitespace()
        .map(|token| format!("\"{}\"", token.replace('"', "\"\"")))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use orch_domain::RagConfig;

    use super::{escape_fts_query, reindex_blocking, search_blocking};
    use crate::rag::chunking::chunk_text;
    use crate::rag::rag_paths::rag_dir;

    #[test]
    fn fts_query_quotes_tokens() {
        assert!(escape_fts_query("hello world").contains('"'));
    }

    #[test]
    fn index_and_search_roundtrip() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        std::fs::create_dir_all(root.join(".orch-v3/knowledge")).expect("knowledge");
        std::fs::write(root.join(".orch-v3/knowledge/note.md"), "Rust_orchestration_retrieval")
            .expect("write");
        let config = RagConfig::default_disabled().with_enabled(true);
        reindex_blocking(root, &config).expect("reindex");
        assert!(rag_dir(root).join("index.sqlite").exists());
        let hits = search_blocking(root, &escape_fts_query("orchestration"), 5).expect("search");
        assert_ne!(hits.len(), 0);
    }

    #[test]
    fn chunking_unit() {
        let parts = chunk_text("abcd", 2, 0);
        assert_eq!(parts, vec!["ab", "cd"]);
    }

    #[test]
    fn reindex_removes_deleted_file_from_search() {
        let temp = tempfile::tempdir().expect("tempdir");
        let root = temp.path();
        let knowledge = root.join(".orch-v3/knowledge");
        std::fs::create_dir_all(&knowledge).expect("knowledge");
        let doc = knowledge.join("gone.md");
        std::fs::write(&doc, "unique_removed_token_xyz").expect("write");
        let config = RagConfig::default_disabled().with_enabled(true);
        reindex_blocking(root, &config).expect("reindex");
        let hits = search_blocking(root, &escape_fts_query("unique_removed_token_xyz"), 5)
            .expect("search");
        assert_eq!(hits.len(), 1);
        std::fs::remove_file(&doc).expect("delete");
        reindex_blocking(root, &config).expect("reindex after delete");
        let hits = search_blocking(root, &escape_fts_query("unique_removed_token_xyz"), 5)
            .expect("search after delete");
        assert_eq!(hits.len(), 0);
    }
}
