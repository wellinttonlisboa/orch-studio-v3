//! [`CardPipeline`] — Stage pipeline of one card.

use super::card::Card;
use super::card_pipeline_step::CardPipelineStep;
use super::card_rollout_record::CardRolloutRecord;
use super::card_stage::CardStage;
use super::next_card_activity::NextCardActivity;
use super::pipeline_attempt::PipelineAttempt;
use super::pipeline_run::PipelineRun;
use super::pipeline_step::PipelineStep;
use super::pipeline_step_status::PipelineStepStatus;
use crate::agent_run::AgentRunStatus;

/// Stage pipeline of a card, computed from the card, its runs, and the rollout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardPipeline {
    /// Eight steps in order.
    pub steps: Vec<CardPipelineStep>,
    /// How many steps are done.
    pub completed: u8,
    /// Sum of recorded durations, in milliseconds.
    pub total_duration_ms: u64,
    /// Step the card is on, when it is not done.
    pub current: Option<PipelineStep>,
    /// Next activity of the card.
    pub next_activity: NextCardActivity,
}

/// Builds the Stage pipeline from the card, its runs, and the rollout.
#[must_use]
pub fn project_card_pipeline(
    card: &Card,
    runs: &[PipelineRun],
    rollout: Option<&CardRolloutRecord>,
    next_activity: NextCardActivity,
    waits_for_person: bool,
    now_unix_ms: u64,
) -> CardPipeline {
    let current = current_step(card, rollout);
    let steps: Vec<CardPipelineStep> = PipelineStep::ALL
        .into_iter()
        .map(|step| step_of(step, current, card, runs, waits_for_person, now_unix_ms))
        .collect();
    let completed =
        u8::try_from(steps.iter().filter(|step| step.status == PipelineStepStatus::Done).count())
            .unwrap_or(8);
    let total_duration_ms = steps.iter().filter_map(|step| step.duration_ms).sum();
    CardPipeline { steps, completed, total_duration_ms, current, next_activity }
}

fn current_step(card: &Card, rollout: Option<&CardRolloutRecord>) -> Option<PipelineStep> {
    match card.stage() {
        CardStage::Specify => Some(PipelineStep::Specify),
        CardStage::Plan => Some(PipelineStep::Plan),
        CardStage::Tasks => Some(PipelineStep::Tasks),
        CardStage::Implement => Some(PipelineStep::Implement),
        CardStage::Review => Some(PipelineStep::Review),
        CardStage::Release => Some(release_step(rollout)),
        CardStage::Done => None,
    }
}

fn release_step(rollout: Option<&CardRolloutRecord>) -> PipelineStep {
    let Some(record) = rollout else {
        return PipelineStep::Release;
    };
    if !record.release_notes_generated() {
        PipelineStep::Release
    } else if !record.homolog_promotion_ready() {
        PipelineStep::Homolog
    } else {
        PipelineStep::Production
    }
}

fn step_of(
    step: PipelineStep,
    current: Option<PipelineStep>,
    card: &Card,
    runs: &[PipelineRun],
    waits_for_person: bool,
    now_unix_ms: u64,
) -> CardPipelineStep {
    let of_step = runs_of(step, runs);
    let attempts = attempts_of(&of_step);
    let duration_ms = duration_of(&of_step, current == Some(step), now_unix_ms);
    let actor = actor_of(step, &of_step);
    let status = status_of(step, current, card, &attempts, waits_for_person);
    CardPipelineStep { step, status, actor, duration_ms, attempts }
}

fn status_of(
    step: PipelineStep,
    current: Option<PipelineStep>,
    card: &Card,
    attempts: &[PipelineAttempt],
    waits_for_person: bool,
) -> PipelineStepStatus {
    if card.stage() == CardStage::Done {
        return PipelineStepStatus::Done;
    }
    let Some(now) = current else {
        return PipelineStepStatus::Done;
    };
    if step < now {
        return PipelineStepStatus::Done;
    }
    if step > now {
        return if step.is_human_gate() {
            PipelineStepStatus::Blocked
        } else {
            PipelineStepStatus::Upcoming
        };
    }
    if attempts.iter().any(|attempt| !attempt.retried) {
        return PipelineStepStatus::Failed;
    }
    if waits_for_person || step.is_human_gate() {
        return PipelineStepStatus::Current;
    }
    PipelineStepStatus::Current
}

fn runs_of(step: PipelineStep, runs: &[PipelineRun]) -> Vec<&PipelineRun> {
    let Some(stage) = step.card_stage() else {
        return Vec::new();
    };
    if matches!(step, PipelineStep::Homolog | PipelineStep::Production) {
        return Vec::new();
    }
    let mut of_step: Vec<&PipelineRun> =
        runs.iter().filter(|run| run.stage == Some(stage)).collect();
    of_step.sort_by_key(|run| run.started_at_unix_ms);
    of_step
}

fn attempts_of(runs: &[&PipelineRun]) -> Vec<PipelineAttempt> {
    let mut attempts = Vec::new();
    for (index, run) in runs.iter().enumerate() {
        if run.status != AgentRunStatus::Failed {
            continue;
        }
        let retried = runs.iter().skip(index + 1).any(|later| {
            matches!(later.status, AgentRunStatus::Completed | AgentRunStatus::Running)
        });
        let ended = run.finished_at_unix_ms.unwrap_or(run.started_at_unix_ms);
        attempts.push(PipelineAttempt {
            reason: "tests".to_owned(),
            duration_ms: ended.saturating_sub(run.started_at_unix_ms),
            retried,
        });
    }
    attempts
}

fn duration_of(runs: &[&PipelineRun], current: bool, now_unix_ms: u64) -> Option<u64> {
    if runs.is_empty() {
        return None;
    }
    let mut total = 0_u64;
    let mut counted = false;
    for run in runs {
        if run.status == AgentRunStatus::Failed {
            continue;
        }
        counted = true;
        let ended = run.finished_at_unix_ms.unwrap_or(if current {
            now_unix_ms
        } else {
            run.started_at_unix_ms
        });
        total = total.saturating_add(ended.saturating_sub(run.started_at_unix_ms));
    }
    counted.then_some(total)
}

fn actor_of(step: PipelineStep, runs: &[&PipelineRun]) -> Option<String> {
    if step.is_human_gate() {
        return Some("you".to_owned());
    }
    runs.last().map(|run| run.provider_slug.clone())
}

#[cfg(test)]
mod tests {
    use super::project_card_pipeline;
    use crate::agent_run::AgentRunStatus;
    use crate::board::{
        Card, CardId, CardRolloutRecord, CardStage, NextCardActivity, PipelineRun, PipelineStep,
        PipelineStepStatus,
    };

    fn card_at(stage: CardStage) -> Card {
        let mut card = Card::new(CardId::new("c").expect("id"), "C").expect("card");
        card.go_to(stage);
        card
    }

    fn run(stage: CardStage, status: AgentRunStatus, start: u64, end: Option<u64>) -> PipelineRun {
        PipelineRun {
            stage: Some(stage),
            provider_slug: "claude_code".to_owned(),
            status,
            started_at_unix_ms: start,
            finished_at_unix_ms: end,
        }
    }

    #[test]
    fn implement_marks_earlier_steps_done_and_gates_blocked() {
        let card = card_at(CardStage::Implement);
        let runs = [
            run(CardStage::Specify, AgentRunStatus::Completed, 0, Some(12 * 60_000)),
            run(CardStage::Plan, AgentRunStatus::Completed, 12 * 60_000, Some(30 * 60_000)),
            run(CardStage::Tasks, AgentRunStatus::Completed, 30 * 60_000, Some(36 * 60_000)),
            run(CardStage::Implement, AgentRunStatus::Failed, 36 * 60_000, Some(39 * 60_000)),
            run(CardStage::Implement, AgentRunStatus::Running, 39 * 60_000, None),
        ];
        let pipeline = project_card_pipeline(
            &card,
            &runs,
            None,
            NextCardActivity::RunStage { stage: CardStage::Implement },
            false,
            81 * 60_000,
        );
        assert_eq!(pipeline.completed, 3);
        assert_eq!(pipeline.current, Some(PipelineStep::Implement));
        let of = |step| pipeline.steps.iter().find(|row| row.step == step).expect("step");
        assert_eq!(of(PipelineStep::Specify).status, PipelineStepStatus::Done);
        assert_eq!(of(PipelineStep::Implement).status, PipelineStepStatus::Current);
        assert_eq!(of(PipelineStep::Implement).attempts.len(), 1);
        assert!(of(PipelineStep::Implement).attempts[0].retried);
        assert_eq!(of(PipelineStep::Implement).duration_ms, Some(42 * 60_000));
        assert_eq!(pipeline.total_duration_ms, 78 * 60_000);
        assert_eq!(of(PipelineStep::Review).status, PipelineStepStatus::Upcoming);
        assert_eq!(of(PipelineStep::Homolog).status, PipelineStepStatus::Blocked);
        assert_eq!(of(PipelineStep::Production).status, PipelineStepStatus::Blocked);
        assert_eq!(of(PipelineStep::Homolog).actor.as_deref(), Some("you"));
    }

    #[test]
    fn release_moves_to_homolog_after_release_notes() {
        let card = card_at(CardStage::Release);
        let mut rollout = CardRolloutRecord::bootstrap(card.id().clone(), None);
        rollout.mark_release_generated(false);
        let pipeline = project_card_pipeline(
            &card,
            &[],
            Some(&rollout),
            NextCardActivity::RecordHomologDeployment,
            true,
            0,
        );
        assert_eq!(pipeline.current, Some(PipelineStep::Homolog));
        let homolog =
            pipeline.steps.iter().find(|row| row.step == PipelineStep::Homolog).expect("h");
        assert_eq!(homolog.status, PipelineStepStatus::Current);
        let production =
            pipeline.steps.iter().find(|row| row.step == PipelineStep::Production).expect("p");
        assert_eq!(production.status, PipelineStepStatus::Blocked);
    }

    #[test]
    fn a_done_card_completes_every_step() {
        let card = card_at(CardStage::Done);
        let pipeline =
            project_card_pipeline(&card, &[], None, NextCardActivity::Complete, false, 0);
        assert_eq!(pipeline.completed, 8);
        assert_eq!(pipeline.current, None);
        assert!(pipeline.steps.iter().all(|step| step.status == PipelineStepStatus::Done));
    }

    #[test]
    fn an_unretried_failure_stays_failed() {
        let card = card_at(CardStage::Implement);
        let runs = [run(CardStage::Implement, AgentRunStatus::Failed, 0, Some(3 * 60_000))];
        let pipeline = project_card_pipeline(
            &card,
            &runs,
            None,
            NextCardActivity::RunStage { stage: CardStage::Implement },
            false,
            3 * 60_000,
        );
        let implement =
            pipeline.steps.iter().find(|row| row.step == PipelineStep::Implement).expect("i");
        assert_eq!(implement.status, PipelineStepStatus::Failed);
        assert!(!implement.attempts[0].retried);
    }
}
