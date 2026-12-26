//! Planner matrix tests for flow × track combinations.

use super::{
    Card, CardArtifactPresence, CardId, CardPhase, CardReconciliationInput,
    CardReconciliationPlanner, CardReviewPlannerSnapshot, CardReviewReport,
    CardRolloutPlannerSnapshot, CardSize, CardType, CreateCardParams, HumanGate, NextCardActivity,
};

fn review_default() -> CardReviewPlannerSnapshot {
    CardReviewPlannerSnapshot::default_missing(false)
}

fn rollout_default() -> CardRolloutPlannerSnapshot {
    CardRolloutPlannerSnapshot::default_missing()
}

fn planner_input(
    card: &Card,
    artifacts: CardArtifactPresence,
    active_run: Option<crate::agent_run::AgentRunStatus>,
    review: CardReviewPlannerSnapshot,
) -> CardReconciliationInput<'_> {
    CardReconciliationInput::new(card, artifacts, active_run, review, rollout_default())
}

#[test]
fn approved_gate4_verdict_does_not_retrap_in_review_planner() {
    let mut c = card(CardType::Feature, CardSize::Medium);
    c.approve_gate(HumanGate::Spec);
    c.approve_gate(HumanGate::Plan);
    c.approve_gate(HumanGate::Prompts);
    c.approve_gate(HumanGate::Verdict);
    c.set_phase(CardPhase::Review).expect("review phase");
    let artifacts = CardArtifactPresence {
        spec_md: true,
        plan_md: true,
        tasks_md: true,
        prompts_dir: true,
        review_md: true,
        ..CardArtifactPresence::default()
    };
    let review = CardReviewPlannerSnapshot::from_report(
        &CardReviewReport::empty().with_tests_collected(true).with_scan_collected(true),
        true,
    );
    let input = planner_input(&c, artifacts, None, review);
    let next = CardReconciliationPlanner::plan(input);
    assert_ne!(next, NextCardActivity::AwaitHumanGate { gate: HumanGate::Verdict });
}

#[test]
fn review_track_requests_test_run_first() {
    let mut c = card(CardType::Feature, CardSize::Medium);
    c.approve_gate(HumanGate::Spec);
    c.approve_gate(HumanGate::Plan);
    c.approve_gate(HumanGate::Prompts);
    c.set_phase(CardPhase::Review).expect("review phase");
    let artifacts = CardArtifactPresence {
        spec_md: true,
        plan_md: true,
        tasks_md: true,
        prompts_dir: true,
        review_md: false,
        ..CardArtifactPresence::default()
    };
    let input = planner_input(&c, artifacts, None, review_default());
    assert_eq!(CardReconciliationPlanner::plan(input), NextCardActivity::TestRun);
}

fn card(card_type: CardType, card_size: CardSize) -> Card {
    let slug = match (card_type, card_size) {
        (CardType::Feature, CardSize::Small) => "feat-s",
        (CardType::Feature, CardSize::Medium) => "feat-m",
        (CardType::Feature, CardSize::Large) => "feat-l",
        (CardType::Bug, CardSize::Small) => "bug-s",
        (CardType::Bug, CardSize::Medium) => "bug-m",
        (CardType::Bug, CardSize::Large) => "bug-l",
        (CardType::Hotfix, CardSize::Small) => "hot-s",
        (CardType::Hotfix, CardSize::Medium) => "hot-m",
        (CardType::Hotfix, CardSize::Large) => "hot-l",
        (CardType::Chore, CardSize::Small) => "chore-s",
        (CardType::Chore, CardSize::Medium) => "chore-m",
        (CardType::Chore, CardSize::Large) => "chore-l",
    };
    Card::create(CreateCardParams {
        id: CardId::new(slug).expect("id"),
        title: "Test".to_owned(),
        description: None,
        card_type,
        card_size,
        sprint_id: None,
        owner_handle: None,
    })
    .expect("card")
}

#[test]
fn missing_spec_requests_scaffold() {
    let c = card(CardType::Feature, CardSize::Medium);
    let input = planner_input(&c, CardArtifactPresence::default(), None, review_default());
    assert_eq!(CardReconciliationPlanner::plan(input), NextCardActivity::ScaffoldSpec);
}

#[test]
fn spec_without_gate_awaits_spec_approval() {
    let c = card(CardType::Feature, CardSize::Medium);
    let artifacts = CardArtifactPresence { spec_md: true, ..CardArtifactPresence::default() };
    let input = planner_input(&c, artifacts, None, review_default());
    assert_eq!(
        CardReconciliationPlanner::plan(input),
        NextCardActivity::AwaitHumanGate { gate: HumanGate::Spec }
    );
}

#[test]
fn all_feature_sizes_eventually_require_plan_gate() {
    for size in [CardSize::Small, CardSize::Medium, CardSize::Large] {
        let mut c = card(CardType::Feature, size);
        c.approve_gate(HumanGate::Spec);
        let artifacts = CardArtifactPresence {
            spec_md: true,
            plan_md: true,
            tasks_md: true,
            prompts_dir: true,
            review_md: false,
            ..CardArtifactPresence::default()
        };
        let input = planner_input(&c, artifacts, None, review_default());
        let activity = CardReconciliationPlanner::plan(input);
        assert!(
            matches!(
                activity,
                NextCardActivity::AwaitHumanGate { gate: HumanGate::Plan }
                    | NextCardActivity::RunSkill { .. }
                    | NextCardActivity::WaitForAgentSlot
            ),
            "unexpected for feature {size:?}: {activity:?}"
        );
    }
}

#[test]
fn hotfix_skips_plan_phases_and_prompts() {
    let mut c = card(CardType::Hotfix, CardSize::Small);
    c.approve_gate(HumanGate::Spec);
    let artifacts = CardArtifactPresence { spec_md: true, ..CardArtifactPresence::default() };
    let input = planner_input(&c, artifacts, None, review_default());
    match CardReconciliationPlanner::plan(input) {
        NextCardActivity::RunSkill { phase, .. } => {
            assert_ne!(phase, CardPhase::Analysis);
            assert_ne!(phase, CardPhase::Prompts);
        }
        other => assert!(matches!(other, NextCardActivity::RunSkill { .. }), "got {other:?}"),
    }
}

#[test]
fn running_agent_yields_wait_for_slot() {
    let c = card(CardType::Bug, CardSize::Large);
    let input = planner_input(
        &c,
        CardArtifactPresence::default(),
        Some(crate::agent_run::AgentRunStatus::Running),
        review_default(),
    );
    assert_eq!(CardReconciliationPlanner::plan(input), NextCardActivity::WaitForAgentSlot);
}

#[test]
fn nine_tracks_spec_gate_before_plan_or_skill() {
    let combos = [
        (CardType::Feature, CardSize::Small),
        (CardType::Feature, CardSize::Medium),
        (CardType::Feature, CardSize::Large),
        (CardType::Bug, CardSize::Small),
        (CardType::Bug, CardSize::Medium),
        (CardType::Bug, CardSize::Large),
        (CardType::Hotfix, CardSize::Small),
        (CardType::Hotfix, CardSize::Medium),
        (CardType::Hotfix, CardSize::Large),
    ];
    for (card_type, card_size) in combos {
        let c = card(card_type, card_size);
        let artifacts = CardArtifactPresence { spec_md: true, ..CardArtifactPresence::default() };
        let input = planner_input(&c, artifacts, None, review_default());
        assert_eq!(
            CardReconciliationPlanner::plan(input),
            NextCardActivity::AwaitHumanGate { gate: HumanGate::Spec },
            "{card_type:?} {card_size:?}"
        );
    }
}
