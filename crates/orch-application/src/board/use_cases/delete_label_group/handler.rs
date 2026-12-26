use orch_domain::{LabelGroupId, ProjectId};

use super::query::DeleteLabelGroupQuery;
use crate::board::ports::LabelGroupRepository;
use crate::shared::ports::PortError;

pub struct DeleteLabelGroupHandler<'a> {
    labels: &'a dyn LabelGroupRepository,
}

impl<'a> DeleteLabelGroupHandler<'a> {
    #[must_use]
    pub const fn new(labels: &'a dyn LabelGroupRepository) -> Self {
        Self { labels }
    }

    pub async fn handle(&self, query: DeleteLabelGroupQuery) -> Result<(), PortError> {
        let id = LabelGroupId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let project_id = query
            .project_id
            .map(|raw| ProjectId::new(raw).map_err(|e| PortError::Validation(e.to_string())))
            .transpose()?;
        self.labels.delete(&id, project_id.as_ref()).await
    }
}
