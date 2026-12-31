//! [`Workspace`] aggregate: a named group of projects.

use super::{WorkspaceError, WorkspaceId, WorkspaceName};

/// Projects that work together, such as a producer and its consumers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Workspace {
    id: WorkspaceId,
    name: WorkspaceName,
    project_ids: Vec<String>,
}

impl Workspace {
    /// Creates a workspace. Membership may be empty until projects are added.
    pub fn new(
        id: WorkspaceId,
        name: WorkspaceName,
        project_ids: Vec<String>,
    ) -> Result<Self, WorkspaceError> {
        let project_ids = unique_projects(project_ids)?;
        Ok(Self { id, name, project_ids })
    }

    /// Replaces the member projects.
    pub fn with_members(self, project_ids: Vec<String>) -> Result<Self, WorkspaceError> {
        Self::new(self.id, self.name, project_ids)
    }

    /// Renames the workspace.
    #[must_use]
    pub fn renamed(self, name: WorkspaceName) -> Self {
        Self { name, ..self }
    }

    /// Id.
    #[must_use]
    pub fn id(&self) -> &WorkspaceId {
        &self.id
    }

    /// Display name.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Member project ids, in the order they were given.
    #[must_use]
    pub fn project_ids(&self) -> &[String] {
        &self.project_ids
    }

    /// Whether `project_id` belongs to this workspace.
    #[must_use]
    pub fn contains(&self, project_id: &str) -> bool {
        self.project_ids.iter().any(|own| own == project_id)
    }

    /// Whether every id is a member and there are at least two.
    pub fn require_initiative_members(&self, project_ids: &[String]) -> Result<(), WorkspaceError> {
        if project_ids.len() < 2 {
            return Err(WorkspaceError::TooFewProjects);
        }
        for id in project_ids {
            if !self.contains(id) {
                return Err(WorkspaceError::InvalidProject(id.clone()));
            }
        }
        unique_projects(project_ids.to_vec())?;
        Ok(())
    }
}

fn unique_projects(project_ids: Vec<String>) -> Result<Vec<String>, WorkspaceError> {
    let mut seen = Vec::new();
    for id in project_ids {
        let trimmed = id.trim().to_owned();
        if trimmed.is_empty() {
            return Err(WorkspaceError::InvalidProject(id));
        }
        if seen.iter().any(|own| own == &trimmed) {
            return Err(WorkspaceError::DuplicateProject(trimmed));
        }
        seen.push(trimmed);
    }
    Ok(seen)
}

#[cfg(test)]
mod tests {
    use super::Workspace;
    use crate::{WorkspaceId, WorkspaceName};

    #[test]
    fn an_initiative_needs_two_members_of_the_workspace() {
        let workspace = Workspace::new(
            WorkspaceId::new("sansys").expect("id"),
            WorkspaceName::new("Sansys").expect("name"),
            vec!["sansys-shared".into(), "sansys-pay".into(), "sansys-agency".into()],
        )
        .expect("workspace");
        assert!(
            workspace
                .require_initiative_members(&["sansys-shared".into(), "sansys-pay".into()])
                .is_ok()
        );
        assert!(workspace.require_initiative_members(&["sansys-shared".into()]).is_err());
        assert!(
            workspace
                .require_initiative_members(&["sansys-shared".into(), "other".into()])
                .is_err()
        );
    }
}
