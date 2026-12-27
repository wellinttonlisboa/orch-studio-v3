//! [`SprintStatus`] enumeration.

use super::error::SprintError;

/// Lifecycle status of a sprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SprintStatus {
    /// Not started.
    Planned,
    /// Currently active.
    Active,
    /// Finished successfully.
    Completed,
    /// Removed from active planning views.
    Archived,
}

impl SprintStatus {
    /// Stable API token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Planned => "planned",
            Self::Active => "active",
            Self::Completed => "completed",
            Self::Archived => "archived",
        }
    }

    /// Parses a stable API token.
    pub fn from_str_token(raw: &str) -> Option<Self> {
        match raw {
            "planned" => Some(Self::Planned),
            "active" => Some(Self::Active),
            "completed" => Some(Self::Completed),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }

    /// Moves to [`Self::Active`] from planned.
    pub fn activate(self) -> Result<Self, SprintError> {
        match self {
            Self::Planned => Ok(Self::Active),
            other => Err(SprintError::InvalidSprintStatusTransition {
                from: other.as_str(),
                to: Self::Active.as_str(),
            }),
        }
    }

    /// Marks complete from active.
    pub fn complete(self) -> Result<Self, SprintError> {
        match self {
            Self::Active => Ok(Self::Completed),
            other => Err(SprintError::InvalidSprintStatusTransition {
                from: other.as_str(),
                to: Self::Completed.as_str(),
            }),
        }
    }

    /// Archives from planned, active, or completed.
    pub fn archive(self) -> Result<Self, SprintError> {
        match self {
            Self::Archived => Err(SprintError::InvalidSprintStatusTransition {
                from: self.as_str(),
                to: Self::Archived.as_str(),
            }),
            _ => Ok(Self::Archived),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SprintStatus;
    use crate::sprints::error::SprintError;

    #[test]
    fn activate_from_planned() {
        assert_eq!(SprintStatus::Planned.activate().expect("ok"), SprintStatus::Active);
    }

    #[test]
    fn reject_activate_from_active() {
        assert!(matches!(
            SprintStatus::Active.activate().unwrap_err(),
            SprintError::InvalidSprintStatusTransition { .. }
        ));
    }

    #[test]
    fn complete_from_active() {
        assert_eq!(SprintStatus::Active.complete().expect("ok"), SprintStatus::Completed);
    }

    #[test]
    fn archive_from_completed() {
        assert_eq!(SprintStatus::Completed.archive().expect("ok"), SprintStatus::Archived);
    }
}
