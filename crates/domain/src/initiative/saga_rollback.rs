//! [`saga_rollback`].

use super::{ChildCard, LinkedChangeset, SagaStep};

/// Compensating steps of a cancel, in reverse merge order: Draft PRs, then worktrees and branches.
#[must_use]
pub fn saga_rollback(
    children: &[ChildCard],
    changeset: &LinkedChangeset,
    queued_ids: &[String],
) -> Vec<SagaStep> {
    let mut steps = Vec::new();
    let mut entries: Vec<_> = changeset.entries().iter().collect();
    entries.sort_by_key(|entry| std::cmp::Reverse(entry.order()));
    for entry in entries {
        if let Some(pull_request) = entry.pull_request() {
            steps.push(SagaStep::CloseDraftPr {
                project_id: entry.project_id().to_owned(),
                pull_request: pull_request.to_owned(),
            });
        }
    }
    let mut cards: Vec<_> = children.iter().collect();
    cards.sort_by_key(|child| std::cmp::Reverse(child.wave()));
    for child in cards {
        if let Some(card_id) = child.card_id() {
            steps.push(SagaStep::RemoveWorktree {
                project_id: child.project_id().to_owned(),
                card_id: card_id.to_owned(),
            });
        }
        if let Some(branch) = child.branch() {
            steps.push(SagaStep::RemoveBranch {
                project_id: child.project_id().to_owned(),
                branch: branch.to_owned(),
            });
        }
    }
    for queue_id in queued_ids {
        steps.push(SagaStep::RevertQueued { queue_id: queue_id.clone() });
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::saga_rollback;
    use crate::{ChangesetEntry, ChildCard, LinkedChangeset, SagaStep};

    #[test]
    fn rollback_closes_prs_then_removes_worktrees_in_reverse() {
        let children = vec![
            ChildCard::planned("shared", "Publish", 1, true, vec![]).started(
                "card-1",
                "/wt/1",
                "initiative/init-1",
                None,
            ),
            ChildCard::planned("pay", "Implement", 2, false, vec!["shared".into()]).started(
                "card-2",
                "/wt/2",
                "initiative/init-1",
                None,
            ),
        ];
        let changeset = LinkedChangeset::with_entries(vec![
            ChangesetEntry::new(1, "shared", "Publish", None).opened(
                "card-1",
                "Draft PR #101",
                "passed",
                1,
                0,
            ),
            ChangesetEntry::new(2, "pay", "Implement", Some("Draft PR #101".into())).opened(
                "card-2",
                "Draft PR #318",
                "running",
                1,
                0,
            ),
        ]);
        let steps = saga_rollback(&children, &changeset, &["q1".into()]);
        assert!(matches!(
            &steps[0],
            SagaStep::CloseDraftPr { pull_request, .. } if pull_request == "Draft PR #318"
        ));
        assert!(matches!(
            &steps[1],
            SagaStep::CloseDraftPr { pull_request, .. } if pull_request == "Draft PR #101"
        ));
        assert!(
            matches!(&steps[2], SagaStep::RemoveWorktree { card_id, .. } if card_id == "card-2")
        );
        assert!(
            matches!(steps.last(), Some(SagaStep::RevertQueued { queue_id }) if queue_id == "q1")
        );
    }
}
