//! Sprint scope parsing for use cases.

use orch_domain::SprintScope;

use crate::shared::ports::PortError;

/// Maps API scope tokens to a [`SprintScope`].
pub fn parse_scope(kind: &str, project_id: Option<String>) -> Result<SprintScope, PortError> {
    match kind {
        "global" => Ok(SprintScope::Global),
        "project" => {
            let raw =
                project_id.ok_or_else(|| PortError::Validation("project_id required".into()))?;
            let id = orch_domain::ProjectId::new(raw)
                .map_err(|e| PortError::Validation(e.to_string()))?;
            Ok(SprintScope::Project(id))
        }
        other => Err(PortError::Validation(format!("unknown sprint scope: {other}"))),
    }
}
