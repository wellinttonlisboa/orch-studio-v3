//! What the planner recommends at each stage.

use super::{
    Card, CardArtifactPresence, CardChecksPlannerSnapshot, CardId, CardReconciliationInput,
    CardReconciliationPlanner, CardReviewPlannerSnapshot, CardReviewReport,
    CardRolloutPlannerSnapshot, CardRolloutRecord, CardSize, CardStage, CodeReview,
    CreateCardParams, DeploymentStatus, HumanGate, NextCardActivity, ReviewFinding,
    ReviewFindingSeverity, RolloutDeployment, RolloutDeploymentPatch, RolloutEnvironment,
    ValidationCheckStatus,
};
use crate::agent_run::AgentRunStatus;
use crate::sdd::{SpecCheck, SpecCheckReport, SpecChecks, TasksMdSummary, parse_tasks_md};

struct Scene {
    card: Card,
    artifacts: CardArtifactPresence,
    last_run: Option<AgentRunStatus>,
    checks: CardChecksPlannerSnapshot,
    review: CardReviewPlannerSnapshot,
    rollout: CardRolloutPlannerSnapshot,
}

impl Scene {
    fn new(card_size: CardSize) -> Self {
        let card = Card::create(CreateCardParams {
            id: CardId::new("c").expect("id"),
            human_id: None,
            title: "Test".to_owned(),
            description: None,
            card_size,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card");
        Self {
            card,
            artifacts: CardArtifactPresence::default(),
            last_run: None,
            checks: CardChecksPlannerSnapshot::default(),
            review: CardReviewPlannerSnapshot::from_report(&CardReviewReport::empty()),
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
            self.checks,
            self.review.clone(),
            self.rollout,
        ))
    }
}

fn found() -> SpecCheckReport {
    SpecCheckReport { summary: String::new(), items: Vec::new(), outdated: false }
}

fn tasks(text: &str) -> TasksMdSummary {
    parse_tasks_md(text).expect("tasks")
}

const fn check(check: SpecCheck) -> NextCardActivity {
    NextCardActivity::RunCheck { check }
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
fn a_large_card_goes_through_every_stage_in_order() {
    let mut scene = Scene::new(CardSize::Large);
    assert_eq!(scene.next(), run(CardStage::Specify));
    scene.artifacts.spec_md = true;
    assert_eq!(scene.next(), gate(HumanGate::Spec));
    scene.approve(&[HumanGate::Spec]);
    assert_eq!(scene.next(), run(CardStage::Plan));
    scene.artifacts.plan_md = true;
    assert_eq!(scene.next(), check(SpecCheck::Checklist));
    let mut checks = SpecChecks::default();
    let open = tasks("- [ ] T001 One");
    scene.checks = CardChecksPlannerSnapshot::new(&checks, true, &open);
    assert_eq!(scene.next(), gate(HumanGate::Plan));
    scene.approve(&[HumanGate::Plan]);
    assert_eq!(scene.next(), run(CardStage::Tasks));
    scene.artifacts.tasks_md = true;
    assert_eq!(scene.next(), check(SpecCheck::Analyze));
    checks = checks.analyzed(found());
    scene.checks = CardChecksPlannerSnapshot::new(&checks, true, &open);
    assert_eq!(scene.next(), gate(HumanGate::Prompts));
    scene.approve(&[HumanGate::Prompts]);
    assert_eq!(scene.next(), run(CardStage::Implement));
    scene.last_run = Some(AgentRunStatus::Failed);
    assert_eq!(scene.next(), run(CardStage::Implement), "a failed run implemented nothing");
    scene.last_run = Some(AgentRunStatus::Completed);
    assert_eq!(scene.next(), check(SpecCheck::Converge));
    checks = checks.compared(found());
    scene.checks = CardChecksPlannerSnapshot::new(&checks, true, &tasks("- [x] T001 One"));
    assert_eq!(scene.next(), NextCardActivity::TestRun);
}

#[test]
fn what_the_code_misses_is_done_and_compared_again_a_few_times() {
    let mut scene = Scene::new(CardSize::Medium);
    scene.approve(&[HumanGate::Spec, HumanGate::Plan]);
    scene.card.go_to(CardStage::Implement);
    scene.last_run = Some(AgentRunStatus::Completed);
    let left = tasks("- [x] T001 One\n- [ ] T002 Two");
    let mut checks = SpecChecks::default();
    for _ in 0..3 {
        scene.checks = CardChecksPlannerSnapshot::new(&checks, false, &left);
        assert_eq!(scene.next(), check(SpecCheck::Converge));
        checks = checks.compared(found());
        scene.checks = CardChecksPlannerSnapshot::new(&checks, false, &left);
        assert_eq!(scene.next(), run(CardStage::Implement), "the new task");
        checks = checks.code_changed();
    }
    scene.checks = CardChecksPlannerSnapshot::new(&checks, false, &left);
    assert_eq!(scene.next(), NextCardActivity::TestRun, "a person looks at it now");

    // A check that failed does not ask for the work again.
    scene.last_run = Some(AgentRunStatus::Failed);
    scene.checks =
        CardChecksPlannerSnapshot::new(&SpecChecks::default(), false, &tasks("- [x] T001 One"));
    assert_eq!(scene.next(), check(SpecCheck::Converge));
}

#[test]
fn a_small_card_waits_for_a_person_only_with_its_plan() {
    let mut scene = Scene::new(CardSize::Small);
    scene.artifacts.spec_md = true;
    assert_eq!(scene.next(), run(CardStage::Plan));
    scene.card.step_to(CardStage::Plan).expect("plan");
    scene.artifacts.plan_md = true;
    assert_eq!(scene.next(), gate(HumanGate::Plan));
    scene.approve(&[HumanGate::Plan]);
    scene.artifacts.tasks_md = true;
    assert_eq!(scene.next(), run(CardStage::Implement));
}

#[test]
fn a_decision_passed_by_is_asked_for_before_anything_else() {
    let mut scene = Scene::new(CardSize::Medium);
    scene.card.go_to(CardStage::Implement);
    assert_eq!(scene.next(), gate(HumanGate::Spec));
    scene.approve(&[HumanGate::Spec]);
    assert_eq!(scene.next(), gate(HumanGate::Plan));
}

#[test]
fn the_changes_are_tested_then_read_by_an_agent_then_judged_by_a_person() {
    let mut scene = Scene::new(CardSize::Small);
    scene.approve(&[HumanGate::Plan]);
    scene.card.go_to(CardStage::Review);
    let mut next = |report: &CardReviewReport| {
        scene.review = CardReviewPlannerSnapshot::from_report(report);
        scene.next()
    };
    let report = CardReviewReport::empty().with_tests_collected(true);
    assert_eq!(next(&report), NextCardActivity::CodeScan);
    let report = report.with_scan_collected(true);
    assert_eq!(next(&report), run(CardStage::Review));
    let problem = ReviewFinding::new("review-1", ReviewFindingSeverity::Major, "No limit");
    let mut failed = report.clone();
    failed = failed.with_findings(vec![ReviewFinding::new(
        "test-unit",
        ReviewFindingSeverity::Blocker,
        "failed",
    )]);
    assert_eq!(next(&failed), NextCardActivity::TriggerAutoFix, "before anyone reads it");
    let found = report.clone().reviewed("One problem", vec![problem]);
    assert_eq!(next(&found), NextCardActivity::TriggerAutoFix);
    assert_eq!(next(&found.with_code_review(CodeReview::default())), run(CardStage::Review));
    assert_eq!(next(&report.reviewed("Fine", Vec::new())), gate(HumanGate::Verdict));
}

#[test]
fn a_release_goes_from_homologation_to_production() {
    let mut scene = Scene::new(CardSize::Small);
    scene.approve(&[HumanGate::Plan, HumanGate::Verdict]);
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
    let mut scene = Scene::new(CardSize::Large);
    scene.last_run = Some(AgentRunStatus::Running);
    assert_eq!(scene.next(), NextCardActivity::WaitForAgentSlot);
}
