//! What the planner recommends at each stage.

use super::{
    Card, CardArtifactPresence, CardId, CardReconciliationInput, CardReconciliationPlanner,
    CardReviewPlannerSnapshot, CardReviewReport, CardRolloutPlannerSnapshot, CardRolloutRecord,
    CardSize, CardStage, CardType, CreateCardParams, DeploymentStatus, HumanGate, NextCardActivity,
    RolloutDeployment, RolloutDeploymentPatch, RolloutEnvironment, ValidationCheckStatus,
};
use crate::agent_run::AgentRunStatus;

struct Scene {
    card: Card,
    artifacts: CardArtifactPresence,
    last_run: Option<AgentRunStatus>,
    review: CardReviewPlannerSnapshot,
    rollout: CardRolloutPlannerSnapshot,
}

impl Scene {
    fn new(card_type: CardType, card_size: CardSize) -> Self {
        let card = Card::create(CreateCardParams {
            id: CardId::new("c").expect("id"),
            title: "Test".to_owned(),
            description: None,
            card_type,
            card_size,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card");
        Self {
            card,
            artifacts: CardArtifactPresence { spec_md: true, ..CardArtifactPresence::default() },
            last_run: None,
            review: CardReviewPlannerSnapshot::default_missing(false),
            rollout: CardRolloutPlannerSnapshot::default(),
        }
    }

    fn approve(&mut self, gates: &[HumanGate]) {
        for gate in gates {
            self.card.approve_gate(*gate);
        }
    }

    fn next(&self) -> NextCardActivity {
        CardReconciliationPlanner::plan(CardReconciliationInput::new(
            &self.card,
            self.artifacts,
            self.last_run,
            self.review.clone(),
            self.rollout,
        ))
    }
}

const fn run(stage: CardStage) -> NextCardActivity {
    NextCardActivity::RunStage { stage }
}

const fn gate(gate: HumanGate) -> NextCardActivity {
    NextCardActivity::AwaitHumanGate { gate }
}

fn deployed(environment: RolloutEnvironment) -> RolloutDeployment {
    let mut deployment = RolloutDeployment::new(environment, "1.0.0");
    deployment.apply_patch(RolloutDeploymentPatch::new(
        "1.0.0".to_owned(),
        String::new(),
        deployment.rollout_percentage(),
        None,
        DeploymentStatus::Deployed,
        None,
        String::new(),
    ));
    deployment
}

#[test]
fn every_track_starts_with_the_spec_and_its_approval() {
    for card_type in [CardType::Feature, CardType::Bug, CardType::Hotfix, CardType::Chore] {
        for card_size in [CardSize::Small, CardSize::Medium, CardSize::Large] {
            let mut scene = Scene::new(card_type, card_size);
            assert_eq!(scene.next(), gate(HumanGate::Spec), "{card_type:?} {card_size:?}");
            scene.artifacts.spec_md = false;
            assert_eq!(scene.next(), NextCardActivity::ScaffoldSpec);
        }
    }
}

#[test]
fn a_large_card_goes_through_every_stage_in_order() {
    let mut scene = Scene::new(CardType::Feature, CardSize::Large);
    scene.approve(&[HumanGate::Spec]);
    assert_eq!(scene.next(), run(CardStage::Analysis));
    scene.artifacts.plan_md = true;
    assert_eq!(scene.next(), gate(HumanGate::Plan));
    scene.approve(&[HumanGate::Plan]);
    assert_eq!(scene.next(), run(CardStage::TestDesign), "the plan alone is not the test design");
    scene.last_run = Some(AgentRunStatus::Completed);
    assert_eq!(scene.next(), run(CardStage::Tasks));
    scene.last_run = None;
    scene.card.step_to(CardStage::Tasks).expect("tasks");
    assert_eq!(scene.next(), run(CardStage::Tasks));
    scene.artifacts.tasks_md = true;
    assert_eq!(scene.next(), run(CardStage::Prompts));
    scene.card.step_to(CardStage::Prompts).expect("prompts");
    scene.artifacts.prompts_dir = true;
    assert_eq!(scene.next(), gate(HumanGate::Prompts));
    scene.approve(&[HumanGate::Prompts]);
    assert_eq!(scene.next(), run(CardStage::Implement));
    scene.last_run = Some(AgentRunStatus::Failed);
    assert_eq!(scene.next(), run(CardStage::Implement), "a failed run implemented nothing");
    scene.last_run = Some(AgentRunStatus::Completed);
    assert_eq!(scene.next(), NextCardActivity::TestRun);
}

#[test]
fn a_hotfix_is_implemented_right_after_its_spec() {
    let mut scene = Scene::new(CardType::Hotfix, CardSize::Small);
    scene.approve(&[HumanGate::Spec]);
    assert_eq!(scene.next(), run(CardStage::Implement));
}

#[test]
fn a_decision_passed_by_is_asked_for_before_anything_else() {
    let mut scene = Scene::new(CardType::Feature, CardSize::Medium);
    scene.card.go_to(CardStage::Implement).expect("implement");
    assert_eq!(scene.next(), gate(HumanGate::Spec));
    scene.approve(&[HumanGate::Spec]);
    assert_eq!(scene.next(), gate(HumanGate::Plan));
}

#[test]
fn a_review_with_its_evidence_waits_for_the_verdict() {
    let mut scene = Scene::new(CardType::Hotfix, CardSize::Small);
    scene.approve(&[HumanGate::Spec]);
    scene.card.go_to(CardStage::Review).expect("review");
    let report = CardReviewReport::empty().with_tests_collected(true);
    scene.review = CardReviewPlannerSnapshot::from_report(&report, true);
    assert_eq!(scene.next(), NextCardActivity::CodeScan);
    let report = report.with_scan_collected(true);
    scene.review = CardReviewPlannerSnapshot::from_report(&report, true);
    assert_eq!(scene.next(), gate(HumanGate::Verdict));
}

#[test]
fn a_release_goes_from_homologation_to_production() {
    let mut scene = Scene::new(CardType::Hotfix, CardSize::Small);
    scene.approve(&[HumanGate::Spec, HumanGate::Verdict]);
    let mut record = CardRolloutRecord::bootstrap(scene.card.id().clone(), None);
    assert_eq!(scene.next(), NextCardActivity::RecordHomologDeployment);

    record.record_deployment(deployed(RolloutEnvironment::Homolog));
    scene.rollout = CardRolloutPlannerSnapshot::from_record(&record);
    assert_eq!(scene.next(), NextCardActivity::CompleteHomologValidation);

    for item in record.validations_mut() {
        item.apply_status(ValidationCheckStatus::Passed, String::new());
    }
    scene.rollout = CardRolloutPlannerSnapshot::from_record(&record);
    assert_eq!(scene.next(), NextCardActivity::PromoteToProduction);

    scene.card.promote_to_production().expect("promote");
    assert_eq!(scene.next(), NextCardActivity::RecordProductionDeployment);
    record.record_deployment(deployed(RolloutEnvironment::Production));
    scene.rollout = CardRolloutPlannerSnapshot::from_record(&record);
    assert_eq!(scene.next(), NextCardActivity::CompleteRelease);
    scene.card.deliver().expect("deliver");
    assert_eq!(scene.next(), NextCardActivity::Complete);
}

#[test]
fn a_running_agent_is_waited_for() {
    let mut scene = Scene::new(CardType::Bug, CardSize::Large);
    scene.last_run = Some(AgentRunStatus::Running);
    assert_eq!(scene.next(), NextCardActivity::WaitForAgentSlot);
}
