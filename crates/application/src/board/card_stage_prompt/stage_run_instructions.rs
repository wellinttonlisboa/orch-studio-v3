//! Stage-specific agent instructions for card stage runs.

use domain::CardStage;

/// Narrative instructions telling the agent which artifacts or Q&A blocks to produce.
pub fn stage_run_instructions(stage: CardStage, has_unanswered_context: bool) -> &'static str {
    match stage {
        CardStage::Specify => {
            if has_unanswered_context {
                "Produce an updated spec.md draft in a fenced ```code-artifact:spec.md``` block \
                 incorporating all answered clarifications. If requirements remain ambiguous, you \
                 may emit additional clarifying questions in ```code-questions``` JSON."
            } else {
                "Analyze the card, repository context, and existing artifacts. Emit clarifying \
                 questions for the user inside a fenced ```code-questions``` block as JSON array: \
                 [{\"question\":\"...\",\"options\":[\"...\"],\"allow_custom\":true}]. Put the \
                 option you recommend first. When no \
                 clarifications are needed, emit an updated spec.md in ```code-artifact:spec.md```."
            }
        }
        CardStage::Analysis | CardStage::TestDesign => {
            "Produce or update plan.md in a fenced ```code-artifact:plan.md``` block with \
             architecture / technical analysis appropriate to this stage."
        }
        CardStage::Tasks => {
            "Produce or update tasks.md in a fenced ```code-artifact:tasks.md``` block with an \
             actionable breakdown."
        }
        CardStage::Prompts => {
            "Produce or update prompts/phase.md in a fenced ```code-artifact:prompts/phase.md``` \
             block with stage prompts for implementation agents."
        }
        CardStage::Implement => {
            "Implement the planned change in the workspace. You may edit files directly. Summarize \
             work in prose; optional artifact fences are not required when code changes are \
             sufficient."
        }
        CardStage::Review => {
            "Produce or update review.md in a fenced ```code-artifact:review.md``` block with \
             findings and recommendations."
        }
        CardStage::Verdict => {
            "Summarize review outcome and list any blocking issues. Use ```code-artifact:review.md``` \
             when an updated review artifact is appropriate."
        }
        CardStage::Release | CardStage::Done => {
            "Produce rollout notes in ```code-artifact:release.md``` when applicable."
        }
    }
}
