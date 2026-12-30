//! [`PlanNode`].

/// One child card in the execution plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanNode {
    project_id: String,
    title: String,
    depends_on: Vec<String>,
    producer: bool,
}

impl PlanNode {
    /// Creates a node. `depends_on` names other project ids.
    #[must_use]
    pub fn new(
        project_id: impl Into<String>,
        title: impl Into<String>,
        depends_on: Vec<String>,
        producer: bool,
    ) -> Self {
        Self { project_id: project_id.into(), title: title.into(), depends_on, producer }
    }

    /// Project of this child card.
    #[must_use]
    pub fn project_id(&self) -> &str {
        &self.project_id
    }

    /// Card title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Projects that must finish first.
    #[must_use]
    pub fn depends_on(&self) -> &[String] {
        &self.depends_on
    }

    /// Whether this node publishes the contract.
    #[must_use]
    pub const fn producer(&self) -> bool {
        self.producer
    }
}
