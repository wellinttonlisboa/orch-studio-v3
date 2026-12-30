//! [`AdditionalRootRepository`] backed by `.code/project.toml`.

use std::path::Path;

use application::project::ports::AdditionalRootRepository;
use application::shared::ports::PortError;
use domain::{AdditionalRoot, AdditionalRootId, OverlayMode, PROJECT_DIR, ProjectPath};
use serde::Deserialize;
use toml::Value;

use crate::shared::safe_project_path::resolve_safe_relative_path;

const PROJECT_TOML: &str = "project.toml";

#[derive(Debug, Deserialize)]
struct StoredAdditionalRoot {
    id: String,
    label: String,
    path: String,
    read_only: bool,
    overlay_mode: String,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct FsAdditionalRootRepository;

impl FsAdditionalRootRepository {
    async fn read_document(path: &Path) -> Result<Value, PortError> {
        let bytes = tokio::fs::read(path)
            .await
            .map_err(|e| PortError::Io(format!("read {}: {e}", path.display())))?;
        let text = String::from_utf8(bytes)
            .map_err(|e| PortError::unreadable("project.invalid_config", e))?;
        toml::from_str(&text).map_err(|e| PortError::unreadable("project.invalid_config", e))
    }

    fn parse_rows(document: &Value) -> Result<Vec<AdditionalRoot>, PortError> {
        let Value::Table(root) = document else {
            return Ok(vec![]);
        };
        let Some(Value::Table(workspace)) = root.get("workspace") else {
            return Ok(vec![]);
        };
        let Some(Value::Array(items)) = workspace.get("additional_roots") else {
            return Ok(vec![]);
        };
        let mut out = Vec::new();
        for item in items {
            let Value::Table(table) = item else {
                continue;
            };
            let Some(id_raw) = table.get("id").and_then(Value::as_str) else {
                continue;
            };
            let row = StoredAdditionalRoot {
                id: id_raw.to_owned(),
                label: table.get("label").and_then(Value::as_str).unwrap_or_default().to_owned(),
                path: table.get("path").and_then(Value::as_str).unwrap_or_default().to_owned(),
                read_only: table.get("read_only").and_then(Value::as_bool).unwrap_or(true),
                overlay_mode: table
                    .get("overlay_mode")
                    .and_then(Value::as_str)
                    .unwrap_or("read_only_mount")
                    .to_owned(),
            };
            let id = AdditionalRootId::new(row.id).map_err(PortError::rejected)?;
            let overlay = OverlayMode::from_str_token(&row.overlay_mode).ok_or_else(|| {
                PortError::invalid("request.invalid_value", row.overlay_mode.clone())
            })?;
            out.push(
                AdditionalRoot::new(id, row.label, row.path, row.read_only, overlay)
                    .map_err(PortError::rejected)?,
            );
        }
        Ok(out)
    }

    async fn validate_path(
        project_root: &Path,
        relative_or_abs: &str,
    ) -> Result<String, PortError> {
        let path = Path::new(relative_or_abs);
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            resolve_safe_relative_path(project_root, relative_or_abs)?
        };
        let canonical = tokio::task::spawn_blocking(move || {
            let canonical = std::fs::canonicalize(&resolved).map_err(|_| {
                PortError::invalid("project.not_a_folder", resolved.display().to_string())
            })?;
            if !canonical.is_dir() {
                let folder = canonical.display().to_string();
                return Err(PortError::invalid("project.not_a_folder", folder));
            }
            Ok(canonical)
        })
        .await
        .map_err(|e| PortError::Io(e.to_string()))??;
        Ok(canonical.to_string_lossy().into_owned())
    }

    fn write_rows(document: &mut Value, rows: &[AdditionalRoot]) {
        let Value::Table(root) = document else {
            return;
        };
        let workspace = root
            .entry("workspace".to_owned())
            .or_insert_with(|| Value::Table(toml::map::Map::new()));
        let Value::Table(table) = workspace else {
            return;
        };
        let array: Vec<Value> = rows
            .iter()
            .map(|row| {
                let mut map = toml::map::Map::new();
                map.insert("id".to_owned(), Value::String(row.id().as_str().to_owned()));
                map.insert("label".to_owned(), Value::String(row.label().to_owned()));
                map.insert("path".to_owned(), Value::String(row.path().to_owned()));
                map.insert("read_only".to_owned(), Value::Boolean(row.read_only()));
                map.insert(
                    "overlay_mode".to_owned(),
                    Value::String(row.overlay_mode().as_str().to_owned()),
                );
                Value::Table(map)
            })
            .collect();
        table.insert("additional_roots".to_owned(), Value::Array(array));
    }
}

#[async_trait::async_trait]
impl AdditionalRootRepository for FsAdditionalRootRepository {
    async fn list(&self, root: &ProjectPath) -> Result<Vec<AdditionalRoot>, PortError> {
        let path = Path::new(root.as_str()).join(PROJECT_DIR).join(PROJECT_TOML);
        let Ok(document) = Self::read_document(&path).await else {
            return Ok(vec![]);
        };
        Self::parse_rows(&document)
    }

    async fn add(&self, root: &ProjectPath, item: &AdditionalRoot) -> Result<(), PortError> {
        let project_root = Path::new(root.as_str());
        let validated_path = Self::validate_path(project_root, item.path()).await?;
        let normalized = AdditionalRoot::new(
            item.id().clone(),
            item.label(),
            validated_path,
            item.read_only(),
            item.overlay_mode(),
        )
        .map_err(PortError::rejected)?;
        let path = project_root.join(PROJECT_DIR).join(PROJECT_TOML);
        let mut document = Self::read_document(&path).await?;
        let mut rows = Self::parse_rows(&document)?;
        if rows.iter().any(|row| row.id() == normalized.id()) {
            return Err(PortError::invalid("project.root_taken", ""));
        }
        rows.push(normalized);
        Self::write_rows(&mut document, &rows);
        let serialized = toml::to_string_pretty(&document)
            .map_err(|e| PortError::unreadable("project.invalid_config", e))?;
        tokio::fs::write(&path, serialized)
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
        Ok(())
    }

    async fn remove(&self, root: &ProjectPath, id: &AdditionalRootId) -> Result<(), PortError> {
        let path = Path::new(root.as_str()).join(PROJECT_DIR).join(PROJECT_TOML);
        let mut document = Self::read_document(&path).await?;
        let mut rows = Self::parse_rows(&document)?;
        let before = rows.len();
        rows.retain(|row| row.id() != id);
        if rows.len() == before {
            return Err(PortError::missing("project.root_not_found", ""));
        }
        Self::write_rows(&mut document, &rows);
        let serialized = toml::to_string_pretty(&document)
            .map_err(|e| PortError::unreadable("project.invalid_config", e))?;
        tokio::fs::write(&path, serialized)
            .await
            .map_err(|e| PortError::Io(format!("write {}: {e}", path.display())))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{AdditionalRootId, OverlayMode};

    #[tokio::test]
    async fn rejects_file_paths_for_additional_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let file_path = dir.path().join("not-a-dir.txt");
        tokio::fs::write(&file_path, b"x").await.expect("write");
        let err =
            FsAdditionalRootRepository::validate_path(dir.path(), file_path.to_str().expect("p"))
                .await
                .expect_err("file must be rejected");
        assert!(matches!(err, PortError::Validation(_)));
    }

    #[tokio::test]
    async fn accepts_directory_paths_for_additional_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let sub = dir.path().join("extra");
        tokio::fs::create_dir(&sub).await.expect("mkdir");
        let validated = FsAdditionalRootRepository::validate_path(dir.path(), "extra")
            .await
            .expect("directory ok");
        assert!(Path::new(&validated).is_dir());
        let id = AdditionalRootId::new("root-1").expect("id");
        let root = AdditionalRoot::new(id, "Extra", &validated, false, OverlayMode::ReadOnlyMount)
            .expect("root");
        assert_eq!(root.path(), validated);
    }

    #[tokio::test]
    async fn a_missing_read_only_field_defaults_to_true() {
        let dir = tempfile::tempdir().expect("tempdir");
        let code = dir.path().join(PROJECT_DIR);
        tokio::fs::create_dir(&code).await.expect("code");
        tokio::fs::write(
            code.join(PROJECT_TOML),
            r#"
[workspace]
additional_roots = [
  { id = "docs", label = "Docs", path = "/docs", overlay_mode = "read_only_mount" },
]
"#,
        )
        .await
        .expect("write");
        let path = ProjectPath::new(dir.path().to_string_lossy().into_owned()).expect("path");
        let roots = FsAdditionalRootRepository.list(&path).await.expect("list");
        assert_eq!(roots.len(), 1);
        assert!(roots[0].read_only());
        assert!(!roots[0].may_write());
    }
}
