use crate::board::ports::LabelGroupRepository;
use crate::shared::ports::PortError;
use orch_domain::{LabelGroup, ProjectId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListLabelGroupsQuery {
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListLabelGroupsOutput {
    pub groups: Vec<LabelGroup>,
}

pub struct ListLabelGroupsHandler<'a> {
    labels: &'a dyn LabelGroupRepository,
}

impl<'a> ListLabelGroupsHandler<'a> {
    #[must_use]
    pub const fn new(labels: &'a dyn LabelGroupRepository) -> Self {
        Self { labels }
    }

    pub async fn handle(
        &self,
        query: ListLabelGroupsQuery,
    ) -> Result<ListLabelGroupsOutput, PortError> {
        let project_id = query
            .project_id
            .map(|id| ProjectId::new(id).map_err(|e| PortError::Validation(e.to_string())))
            .transpose()?;
        let groups = self.labels.list_for_scope(project_id.as_ref()).await?;
        Ok(ListLabelGroupsOutput { groups })
    }
}
