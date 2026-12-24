//! Filesystem [`ProjectFileReader`].

use std::io::Read;
use std::path::Path;

use orch_application::project_files::ports::ProjectFileReader;
use orch_application::shared::ports::PortError;
use orch_domain::{ProjectFilePreview, ProjectPath};

use crate::board::utf8_truncate_limit::truncate_utf8_at_byte_limit;
use crate::shared::safe_project_path::resolve_safe_relative_path;

const MAX_PREVIEW_BYTES: usize = 256 * 1024;

pub struct FsProjectFileReader;

impl Default for FsProjectFileReader {
    fn default() -> Self {
        Self::new()
    }
}

impl FsProjectFileReader {
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

fn is_binary_payload(bytes: &[u8]) -> bool {
    bytes.contains(&0) || std::str::from_utf8(bytes).is_err()
}

#[async_trait::async_trait]
impl ProjectFileReader for FsProjectFileReader {
    async fn read_preview(
        &self,
        project_path: &ProjectPath,
        relative_path: &str,
    ) -> Result<ProjectFilePreview, PortError> {
        let root = Path::new(project_path.as_str());
        let path = resolve_safe_relative_path(root, relative_path)?;
        let metadata = std::fs::metadata(&path)
            .map_err(|e| PortError::Io(format!("metadata {}: {e}", path.display())))?;
        if metadata.is_dir() {
            return Err(PortError::Validation("path is a directory".to_owned()));
        }
        let size_bytes = metadata.len();
        let file = std::fs::File::open(&path)
            .map_err(|e| PortError::Io(format!("open {}: {e}", path.display())))?;
        let read_cap = MAX_PREVIEW_BYTES.saturating_add(1);
        let mut limited = file.take(u64::try_from(read_cap).unwrap_or(u64::MAX));
        let mut bytes = Vec::new();
        limited
            .read_to_end(&mut bytes)
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        let read_was_capped = bytes.len() > MAX_PREVIEW_BYTES;
        while !bytes.is_empty() && std::str::from_utf8(&bytes).is_err() {
            bytes.pop();
        }
        if is_binary_payload(&bytes) {
            return ProjectFilePreview::new(relative_path, size_bytes, true, false, "")
                .map_err(|e| PortError::Validation(e.to_string()));
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| PortError::Repository(format!("utf8 decode: {e}")))?;
        let truncated =
            read_was_capped || size_bytes > u64::try_from(MAX_PREVIEW_BYTES).unwrap_or(u64::MAX);
        let content =
            if truncated { truncate_utf8_at_byte_limit(&text, MAX_PREVIEW_BYTES) } else { text };
        ProjectFilePreview::new(relative_path, size_bytes, false, truncated, content)
            .map_err(|e| PortError::Validation(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[tokio::test]
    async fn rejects_parent_traversal() {
        let dir = TempDir::new().expect("dir");
        let project_path = ProjectPath::new(dir.path().to_string_lossy().as_ref()).expect("path");
        let reader = FsProjectFileReader::new();
        let err = reader.read_preview(&project_path, "../secret").await.expect_err("traversal");
        assert!(matches!(err, PortError::Validation(_)));
    }

    #[tokio::test]
    async fn truncates_utf8_on_char_boundary() {
        let dir = TempDir::new().expect("dir");
        let text = format!("{}ção", "a".repeat(MAX_PREVIEW_BYTES));
        fs::write(dir.path().join("big.txt"), &text).expect("write");
        let project_path = ProjectPath::new(dir.path().to_string_lossy().as_ref()).expect("path");
        let reader = FsProjectFileReader::new();
        let preview = reader.read_preview(&project_path, "big.txt").await.expect("read");
        assert!(preview.truncated());
        assert!(std::str::from_utf8(preview.content().as_bytes()).is_ok());
    }
}
