use orch_domain::LabelGroup;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListLabelGroupsOutput {
    pub groups: Vec<LabelGroup>,
}
