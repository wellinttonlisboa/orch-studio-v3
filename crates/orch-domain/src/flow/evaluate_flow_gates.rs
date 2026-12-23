//! Pure guardrail evaluation for [`super::flow_gate::FlowGate`].

use super::card_gate_context::CardGateContext;
use super::flow_gate::FlowGate;
use super::gate_evaluation::GateEvaluation;
use super::guardrail_check::GuardrailCheck;
use super::guardrail_check_id::GuardrailCheckId;
use super::guardrail_verdict::GuardrailVerdict;
use crate::board::CardId;
use crate::board::CardStatus;

/// Runs built-in guardrails for the requested gate.
pub fn evaluate_flow_gates(
    gate: FlowGate,
    card_id: CardId,
    context: CardGateContext<'_>,
) -> GateEvaluation {
    let checks = match gate {
        FlowGate::CompleteCard => evaluate_complete_card(context),
    };
    GateEvaluation::from_checks(gate, card_id, checks)
}

fn evaluate_complete_card(context: CardGateContext<'_>) -> Vec<GuardrailCheck> {
    let mut checks = Vec::new();
    let card = context.card();

    checks.push(check_title_non_empty(card.title()));
    checks.push(check_description_non_empty(card.description()));
    checks.push(check_blocking_questions(&context));
    checks.push(check_pending_approvals(&context));
    checks.push(check_worktree_clean(&context));
    checks.push(check_rules_lint(&context));

    checks
}

fn check_title_non_empty(title: &str) -> GuardrailCheck {
    let id = GuardrailCheckId::new("card_title_non_empty").expect("id");
    let verdict =
        if title.trim().is_empty() { GuardrailVerdict::Block } else { GuardrailVerdict::Pass };
    GuardrailCheck::new(id, verdict, "flow.guardrail.card_title_non_empty", None)
}

fn check_description_non_empty(description: &str) -> GuardrailCheck {
    let id = GuardrailCheckId::new("card_description_non_empty").expect("id");
    let verdict =
        if description.trim().is_empty() { GuardrailVerdict::Warn } else { GuardrailVerdict::Pass };
    GuardrailCheck::new(id, verdict, "flow.guardrail.card_description_non_empty", None)
}

fn check_blocking_questions(context: &CardGateContext<'_>) -> GuardrailCheck {
    let id = GuardrailCheckId::new("blocking_agent_questions").expect("id");
    let open_blocking = context
        .questions()
        .iter()
        .filter(|q| q.card_id().as_str() == context.card().id().as_str())
        .filter(|q| q.blocks_gate())
        .count();
    let verdict = if open_blocking > 0 { GuardrailVerdict::Block } else { GuardrailVerdict::Pass };
    GuardrailCheck::new(
        id,
        verdict,
        "flow.guardrail.blocking_agent_questions",
        if open_blocking > 0 { Some(open_blocking.to_string()) } else { None },
    )
}

fn check_pending_approvals(context: &CardGateContext<'_>) -> GuardrailCheck {
    let id = GuardrailCheckId::new("pending_required_approvals").expect("id");
    let pending = context
        .approvals()
        .iter()
        .filter(|a| a.card_id().as_str() == context.card().id().as_str())
        .filter(|a| a.blocks_gate())
        .count();
    let verdict = if pending > 0 { GuardrailVerdict::Block } else { GuardrailVerdict::Pass };
    GuardrailCheck::new(
        id,
        verdict,
        "flow.guardrail.pending_required_approvals",
        if pending > 0 { Some(pending.to_string()) } else { None },
    )
}

fn check_worktree_clean(context: &CardGateContext<'_>) -> GuardrailCheck {
    let id = GuardrailCheckId::new("worktree_clean").expect("id");
    let verdict = match context.worktree_dirty() {
        None => GuardrailVerdict::Pass,
        Some(true) => GuardrailVerdict::Block,
        Some(false) => GuardrailVerdict::Pass,
    };
    GuardrailCheck::new(id, verdict, "flow.guardrail.worktree_clean", None)
}

fn check_rules_lint(context: &CardGateContext<'_>) -> GuardrailCheck {
    let id = GuardrailCheckId::new("canonical_rules_lint").expect("id");
    let verdict =
        if context.rules_lint_ok() { GuardrailVerdict::Pass } else { GuardrailVerdict::Warn };
    GuardrailCheck::new(id, verdict, "flow.guardrail.canonical_rules_lint", None)
}

/// Maps a target card status to an optional gate.
#[must_use]
pub fn gate_for_status_transition(from: CardStatus, to: CardStatus) -> Option<FlowGate> {
    let _ = from;
    if to == CardStatus::Done { Some(FlowGate::CompleteCard) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Card;
    use crate::board::CardId;

    #[test]
    fn blocks_done_when_title_empty_is_impossible_for_valid_card() {
        let card_id = CardId::new("c1").expect("id");
        let card = Card::new(card_id.clone(), "Title").expect("card");
        let ctx = CardGateContext::new(&card, &[], &[], None, true);
        let eval = evaluate_flow_gates(FlowGate::CompleteCard, card_id, ctx);
        assert!(eval.allowed());
    }
}
