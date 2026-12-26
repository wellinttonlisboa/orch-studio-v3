use orch_domain::LabelGroup;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LabelGroupDto {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub ordinal: u32,
    pub labels: Vec<CardLabelDto>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CardLabelDto {
    pub id: String,
    pub name: String,
    pub swatch: String,
}

impl From<&LabelGroup> for LabelGroupDto {
    fn from(value: &LabelGroup) -> Self {
        Self {
            id: value.id().as_str().to_owned(),
            name: value.name().to_owned(),
            project_id: value.project_id().map(str::to_owned),
            ordinal: value.ordinal(),
            labels: value
                .labels()
                .iter()
                .map(|label| CardLabelDto {
                    id: label.id().as_str().to_owned(),
                    name: label.name().to_owned(),
                    swatch: label.swatch().to_owned(),
                })
                .collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct UpsertLabelGroupBody {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project_id: Option<String>,
    pub ordinal: u32,
    pub labels: Vec<CardLabelDto>,
}
