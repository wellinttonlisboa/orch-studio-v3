//! Assembles the full agent prompt for a card phase run.

use super::card_phase_prompt_context::CardPhasePromptContext;
use super::phase_run_instructions::phase_run_instructions;

/// Builds the prompt sent to the agent CLI for a phase run.
#[must_use]
pub fn build_card_phase_prompt(ctx: &CardPhasePromptContext) -> String {
    let card = ctx.card();
    let has_answered = !ctx.answered_qas().is_empty();
    let instructions = phase_run_instructions(ctx.phase(), has_answered);

    let mut parts: Vec<String> = Vec::new();
    parts.push(format!(
        "# Orch card phase run\n\n\
         Phase: {}\n\
         Journey step: {}\n\
         Card id: {}\n\
         Title: {}\n\
         Type: {}\n\
         Size: {}\n",
        ctx.phase().as_str(),
        ctx.journey_step().as_str(),
        card.id().as_str(),
        card.title(),
        card.card_type().as_str(),
        card.card_size().as_str(),
    ));

    if !card.description().trim().is_empty() {
        parts.push(format!("## Card description\n\n{}\n", card.description().trim()));
    }

    if !card.label_ids().is_empty() {
        parts.push(format!("## Labels\n\n{}\n", card.label_ids().join(", ")));
    }

    push_optional_artifact(&mut parts, "constitution.md", ctx.constitution_md());
    push_optional_artifact(&mut parts, "spec.md", ctx.spec_md());
    push_optional_artifact(&mut parts, "plan.md", ctx.plan_md());
    push_optional_artifact(&mut parts, "tasks.md", ctx.tasks_md());
    push_optional_artifact(&mut parts, "prompts/phase.md", ctx.phase_prompt_md());
    push_optional_artifact(&mut parts, "review.md", ctx.review_md());

    if has_answered {
        parts.push("## Answered clarifying questions\n".to_owned());
        for qa in ctx.answered_qas() {
            parts.push(format!("- Q: {}\n  A: {}\n", qa.question().trim(), qa.answer().trim()));
        }
    }

    parts.push(format!("## Instructions\n\n{instructions}\n"));
    parts.push(
        "## Output format\n\n\
         Use deterministic fenced blocks:\n\
         - Clarifying questions: ```orch-questions\\n[<json array>]\\n```\n\
         - Artifacts: ```orch-artifact:<relative-path>\\n<markdown body>\\n```\n"
            .to_owned(),
    );

    parts.join("\n")
}

fn push_optional_artifact(parts: &mut Vec<String>, label: &str, body: Option<&str>) {
    if let Some(content) = body.filter(|text| !text.trim().is_empty()) {
        parts.push(format!("## Existing {label}\n\n{content}\n"));
    }
}

#[cfg(test)]
mod tests {
    use orch_domain::{
        Card, CardId, CardJourneyStep, CardPhase, CardSize, CardType, CreateCardParams,
    };

    use super::*;
    use crate::board::card_phase_prompt::CardPhasePromptContextParams;
    use crate::board::card_phase_prompt::answered_qa_entry::AnsweredQaEntry;

    fn sample_card() -> Card {
        Card::create(CreateCardParams {
            id: CardId::new("card-abc").expect("id"),
            title: "Checkout discount".to_owned(),
            description: Some("Apply promo codes at checkout.".to_owned()),
            card_type: CardType::Feature,
            card_size: CardSize::Medium,
            sprint_id: None,
            owner_handle: None,
        })
        .expect("card")
    }

    #[test]
    fn includes_title_description_spec_and_answered_qas() {
        let card = sample_card();
        let ctx = CardPhasePromptContext::from_params(CardPhasePromptContextParams {
            card,
            phase: CardPhase::Specify,
            journey_step: CardJourneyStep::Refinement,
            constitution_md: None,
            spec_md: Some("# Spec draft\n".to_owned()),
            plan_md: None,
            tasks_md: None,
            phase_prompt_md: None,
            review_md: None,
            answered_qas: vec![AnsweredQaEntry::new("Currency?", "USD only")],
        });
        let prompt = build_card_phase_prompt(&ctx);
        assert!(prompt.contains("Checkout discount"));
        assert!(prompt.contains("Apply promo codes"));
        assert!(prompt.contains("## Existing spec.md"));
        assert!(prompt.contains("Currency?"));
        assert!(prompt.contains("USD only"));
        assert!(prompt.contains("orch-questions"));
    }
}
