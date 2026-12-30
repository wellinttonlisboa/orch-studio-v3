//! [`ExecutionPlan`].

use super::{InitiativeError, PlanNode, waves_of};

/// DAG of child cards, one per repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExecutionPlan {
    nodes: Vec<PlanNode>,
    waves: Vec<Vec<String>>,
}

impl ExecutionPlan {
    /// Builds a plan and rejects cycles or unknown members.
    pub fn new(nodes: Vec<PlanNode>, members: &[String]) -> Result<Self, InitiativeError> {
        if nodes.len() != members.len() {
            return Err(InitiativeError::InvalidPlan("one card per repository".to_owned()));
        }
        for member in members {
            if !nodes.iter().any(|node| node.project_id() == member) {
                return Err(InitiativeError::InvalidPlan(member.clone()));
            }
        }
        let waves = waves_of(&nodes)?;
        Ok(Self { nodes, waves })
    }

    /// Producer-first default: the first member publishes, each later member depends on the ones before.
    pub fn producer_first(members: &[String], titles: &[String]) -> Result<Self, InitiativeError> {
        if members.len() < 2 {
            return Err(InitiativeError::InvalidPlan("too few".to_owned()));
        }
        let mut nodes = Vec::new();
        for (index, project_id) in members.iter().enumerate() {
            let title = titles.get(index).cloned().unwrap_or_else(|| project_id.clone());
            let depends_on = members.iter().take(index).cloned().collect();
            nodes.push(PlanNode::new(project_id.clone(), title, depends_on, index == 0));
        }
        Self::new(nodes, members)
    }

    /// Nodes.
    #[must_use]
    pub fn nodes(&self) -> &[PlanNode] {
        &self.nodes
    }

    /// Waves of project ids.
    #[must_use]
    pub fn waves(&self) -> &[Vec<String>] {
        &self.waves
    }

    /// Node of a project.
    #[must_use]
    pub fn node(&self, project_id: &str) -> Option<&PlanNode> {
        self.nodes.iter().find(|node| node.project_id() == project_id)
    }
}
