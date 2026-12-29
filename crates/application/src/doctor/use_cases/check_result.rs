//! How a check ends: [`passed`] or [`problem`].

use domain::{CheckCategory, CheckId, CheckSeverity, DoctorCheck};

use crate::shared::ports::PortError;

/// Nothing to solve.
pub(super) fn passed(id: &str, category: CheckCategory) -> Result<DoctorCheck, PortError> {
    let id = CheckId::new(id).map_err(PortError::rejected)?;
    Ok(DoctorCheck::new(id, category, CheckSeverity::Pass))
}

/// Something is broken or missing, or could be better.
pub(super) fn problem(
    id: &str,
    category: CheckCategory,
    severity: CheckSeverity,
) -> Result<DoctorCheck, PortError> {
    let id = CheckId::new(id).map_err(PortError::rejected)?;
    Ok(DoctorCheck::new(id, category, severity))
}
