//! Wave assignment and cycle detection for an execution plan.

use std::collections::{HashMap, HashSet, VecDeque};

use super::{InitiativeError, PlanNode};

/// Waves of project ids, producer-first. Wave 1 has no dependencies.
pub fn waves_of(nodes: &[PlanNode]) -> Result<Vec<Vec<String>>, InitiativeError> {
    if nodes.is_empty() {
        return Err(InitiativeError::InvalidPlan("empty".to_owned()));
    }
    let mut remaining: HashMap<&str, usize> = HashMap::new();
    let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();
    for node in nodes {
        remaining.insert(node.project_id(), node.depends_on().len());
        for dep in node.depends_on() {
            dependents.entry(dep.as_str()).or_default().push(node.project_id());
        }
    }
    let mut ready: VecDeque<&str> = remaining
        .iter()
        .filter(|(_, count)| **count == 0)
        .map(|(id, _)| *id)
        .collect();
    let mut waves = Vec::new();
    let mut seen = 0usize;
    while !ready.is_empty() {
        let mut wave = Vec::new();
        let width = ready.len();
        for _ in 0..width {
            let Some(id) = ready.pop_front() else {
                break;
            };
            seen += 1;
            wave.push(id.to_owned());
            if let Some(children) = dependents.get(id) {
                for child in children {
                    if let Some(count) = remaining.get_mut(child) {
                        *count = count.saturating_sub(1);
                        if *count == 0 {
                            ready.push_back(child);
                        }
                    }
                }
            }
        }
        wave.sort();
        waves.push(wave);
    }
    if seen != nodes.len() {
        return Err(InitiativeError::Cycle(cycle_hint(nodes)));
    }
    Ok(waves)
}

/// Wave number of a project, starting at 1.
#[must_use]
pub fn wave_of(waves: &[Vec<String>], project_id: &str) -> u32 {
    waves
        .iter()
        .position(|wave| wave.iter().any(|own| own == project_id))
        .map(|index| (index as u32) + 1)
        .unwrap_or(0)
}

fn cycle_hint(nodes: &[PlanNode]) -> String {
    let ids: HashSet<&str> = nodes.iter().map(PlanNode::project_id).collect();
    nodes
        .iter()
        .find(|node| node.depends_on().iter().any(|dep| ids.contains(dep.as_str())))
        .map(|node| node.project_id().to_owned())
        .unwrap_or_else(|| "cycle".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{wave_of, waves_of};
    use crate::PlanNode;

    #[test]
    fn producer_first_waves() {
        let nodes = vec![
            PlanNode::new("sansys-shared", "Publish", vec![], true),
            PlanNode::new("sansys-pay", "Implement", vec!["sansys-shared".into()], false),
            PlanNode::new(
                "sansys-agency",
                "Add",
                vec!["sansys-shared".into(), "sansys-pay".into()],
                false,
            ),
        ];
        let waves = waves_of(&nodes).expect("waves");
        assert_eq!(waves.len(), 3);
        assert_eq!(waves[0], vec!["sansys-shared".to_owned()]);
        assert_eq!(wave_of(&waves, "sansys-pay"), 2);
        assert_eq!(wave_of(&waves, "sansys-agency"), 3);
    }

    #[test]
    fn a_cycle_is_rejected() {
        let nodes = vec![
            PlanNode::new("a", "A", vec!["b".into()], true),
            PlanNode::new("b", "B", vec!["a".into()], false),
        ];
        assert!(waves_of(&nodes).is_err());
    }
}
