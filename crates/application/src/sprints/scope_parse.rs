//! Sprint scope parsing for use cases.

use domain::SprintScope;

use crate::shared::ports::PortError;

/// Maps API scope tokens to a [`SprintScope`].
pub fn parse_scope(kind: &str, project_id: Option<String>) -> Result<SprintScope, PortError> {
    match kind {
        "global" => Ok(SprintScope::Global),
        "project" => {
            let raw = project_id
                .ok_or_else(|| PortError::unreadable("request.missing_field", "project_id"))?;
            let id = domain::ProjectId::new(raw).map_err(PortError::rejected)?;
            Ok(SprintScope::Project(id))
        }
        other => Err(PortError::invalid("request.invalid_value", other.to_string())),
    }
}
