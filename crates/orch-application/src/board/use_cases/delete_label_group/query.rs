#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeleteLabelGroupQuery {
    pub id: String,
    pub project_id: Option<String>,
}
