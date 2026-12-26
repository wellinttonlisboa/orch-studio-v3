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
