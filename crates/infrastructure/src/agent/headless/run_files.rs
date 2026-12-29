//! [`RunFiles`].

use std::io::Write;
use std::path::{Path, PathBuf};

use application::shared::ports::PortError;
use serde_json::Value;
use tempfile::{TempDir, TempPath};

/// Configuration files of one run, readable by the current user only and removed with it.
#[derive(Debug)]
pub struct RunFiles {
    dir: TempDir,
    outside: Vec<TempPath>,
}

impl RunFiles {
    /// Creates an empty folder under `root`. Gemini CLI ignores settings below a folder other
    /// users can write to, so the system temporary folder does not serve.
    pub fn create(root: &Path) -> Result<Self, PortError> {
        let io = |e: std::io::Error| PortError::Io(format!("{}: {e}", root.display()));
        std::fs::create_dir_all(root).map_err(io)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(root, std::fs::Permissions::from_mode(0o700)).map_err(io)?;
        }
        let dir = tempfile::Builder::new().prefix("run-").tempdir_in(root).map_err(io)?;
        Ok(Self { dir, outside: Vec::new() })
    }

    /// Folder of this run.
    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Writes `value` to a new file in `folder`, for a CLI that reads only its own folder, and
    /// returns the file name without extension. The file goes away with the run.
    pub fn write_json_in(&mut self, folder: &Path, value: &Value) -> Result<String, PortError> {
        let io = |e: std::io::Error| PortError::Io(format!("{}: {e}", folder.display()));
        std::fs::create_dir_all(folder).map_err(io)?;
        let mut file = tempfile::Builder::new()
            .prefix("code-studio-run-")
            .suffix(".json")
            .tempfile_in(folder)
            .map_err(io)?;
        file.write_all(value.to_string().as_bytes()).map_err(io)?;
        let path = file.into_temp_path();
        let name = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        self.outside.push(path);
        Ok(name)
    }

    /// Writes `value` at `relative` and returns its full path.
    pub fn write_json(&self, relative: &str, value: &Value) -> Result<PathBuf, PortError> {
        self.write_text(relative, &value.to_string())
    }

    /// Writes `text` at `relative` and returns its full path.
    pub fn write_text(&self, relative: &str, text: &str) -> Result<PathBuf, PortError> {
        let path = self.dir.path().join(relative);
        let io = |e: std::io::Error| PortError::Io(format!("{}: {e}", path.display()));
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(io)?;
        }
        std::fs::write(&path, text).map_err(io)?;
        Ok(path)
    }
}
