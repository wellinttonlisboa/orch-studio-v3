//! Project aggregate.

use crate::{DomainError, ProjectId};

/// Validated filesystem path for a project workspace root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPath(String);

impl ProjectPath {
    /// Creates a path value; rejects empty strings.
    pub fn new(raw: impl Into<String>) -> Result<Self, DomainError> {
        let value = raw.into();
        if value.trim().is_empty() {
            return Err(DomainError::EmptyValue { field: "project path" });
        }
        Ok(Self(value))
    }

    /// Borrow the path string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Project aggregate root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    id: ProjectId,
    display_name: String,
    path: ProjectPath,
}

impl Project {
    /// Constructs a project after validating invariants.
    pub fn new(
        id: ProjectId,
        display_name: impl Into<String>,
        path: ProjectPath,
    ) -> Result<Self, DomainError> {
        let name = display_name.into();
        if name.trim().is_empty() {
            return Err(DomainError::EmptyValue { field: "display name" });
        }
        Ok(Self { id, display_name: name, path })
    }

    /// Project identifier.
    #[must_use]
    pub fn id(&self) -> &ProjectId {
        &self.id
    }

    /// Human-friendly label.
    #[must_use]
    pub fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Root directory on disk.
    #[must_use]
    pub fn path(&self) -> &ProjectPath {
        &self.path
    }
}

#[cfg(test)]
mod tests {
    use super::{Project, ProjectPath};
    use crate::{DomainError, ProjectId};

    #[test]
    fn project_requires_display_name() {
        let id = ProjectId::new("demo").expect("id");
        let path = ProjectPath::new("/tmp/demo").expect("path");
        assert_eq!(
            Project::new(id, "  ", path).unwrap_err(),
            DomainError::EmptyValue { field: "display name" }
        );
    }

    #[test]
    fn project_path_rejects_empty() {
        assert!(ProjectPath::new("").is_err());
    }
}
