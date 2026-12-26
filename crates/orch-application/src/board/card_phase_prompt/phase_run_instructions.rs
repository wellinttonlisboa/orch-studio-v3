//! Phase-specific agent instructions for card phase runs.

use orch_domain::CardPhase;

/// Narrative instructions telling the agent which artifacts or Q&A blocks to produce.
pub fn phase_run_instructions(phase: CardPhase, has_unanswered_context: bool) -> &'static str {
    match phase {
        CardPhase::Specify => {
            if has_unanswered_context {
                "Produce an updated spec.md draft in a fenced ```orch-artifact:spec.md``` block \
                 incorporating all answered clarifications. If requirements remain ambiguous, you \
                 may emit additional clarifying questions in ```orch-questions``` JSON."
            } else {
                "Analyze the card, repository context, and existing artifacts. Emit clarifying \
                 questions for the user inside a fenced ```orch-questions``` block as JSON array: \
                 [{\"question\":\"...\",\"options\":[\"...\"],\"allow_custom\":true}]. When no \
                 clarifications are needed, emit an updated spec.md in ```orch-artifact:spec.md```."
            }
        }
        CardPhase::Analysis | CardPhase::TestDesign => {
            "Produce or update plan.md in a fenced ```orch-artifact:plan.md``` block with \
             architecture / technical analysis appropriate to this phase."
        }
        CardPhase::Tasks => {
            "Produce or update tasks.md in a fenced ```orch-artifact:tasks.md``` block with an \
             actionable breakdown."
        }
        CardPhase::Prompts => {
            "Produce or update prompts/phase.md in a fenced ```orch-artifact:prompts/phase.md``` \
             block with stage prompts for implementation agents."
        }
        CardPhase::Implement => {
            "Implement the planned change in the workspace. You may edit files directly. Summarize \
             work in prose; optional artifact fences are not required when code changes are \
             sufficient."
        }
        CardPhase::Review => {
            "Produce or update review.md in a fenced ```orch-artifact:review.md``` block with \
             findings and recommendations."
        }
        CardPhase::Verdict => {
            "Summarize review outcome and list any blocking issues. Use ```orch-artifact:review.md``` \
             when an updated review artifact is appropriate."
        }
        CardPhase::Homolog | CardPhase::Production => {
            "Produce rollout notes in ```orch-artifact:release.md``` when applicable."
        }
    }
}
