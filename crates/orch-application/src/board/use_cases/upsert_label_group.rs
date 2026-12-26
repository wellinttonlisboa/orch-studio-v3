use crate::board::ports::LabelGroupRepository;
use crate::shared::ports::PortError;
use orch_domain::{CardLabel, CardLabelId, LabelGroup, LabelGroupId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LabelDraft {
    pub id: String,
    pub name: String,
    pub swatch: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpsertLabelGroupQuery {
    pub id: String,
    pub name: String,
    pub project_id: Option<String>,
    pub ordinal: u32,
    pub labels: Vec<LabelDraft>,
}

pub struct UpsertLabelGroupHandler<'a> {
    labels: &'a dyn LabelGroupRepository,
}

impl<'a> UpsertLabelGroupHandler<'a> {
    #[must_use]
    pub const fn new(labels: &'a dyn LabelGroupRepository) -> Self {
        Self { labels }
    }

    pub async fn handle(&self, query: UpsertLabelGroupQuery) -> Result<(), PortError> {
        let id = LabelGroupId::new(query.id).map_err(|e| PortError::Validation(e.to_string()))?;
        let mut group = LabelGroup::new(id.clone(), query.name, query.project_id, query.ordinal)
            .map_err(|e| PortError::Validation(e.to_string()))?;
        let mut labels = Vec::with_capacity(query.labels.len());
        for LabelDraft { id: label_token, name, swatch } in query.labels {
            let label_id =
                CardLabelId::new(label_token).map_err(|e| PortError::Validation(e.to_string()))?;
            labels.push(
                CardLabel::new(label_id, id.clone(), name, swatch)
                    .map_err(|e| PortError::Validation(e.to_string()))?,
            );
        }
        group.set_labels(labels);
        self.labels.upsert(&group).await
    }
}
