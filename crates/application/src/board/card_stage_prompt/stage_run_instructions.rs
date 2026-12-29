//! What the agent is asked to do in each stage.

use domain::{CardSize, CardStage};

/// Instructions of a stage, after the commands of `github/spec-kit`. A small card asks for short
/// documents and no questions.
#[must_use]
pub fn stage_run_instructions(stage: CardStage, size: CardSize) -> String {
    let small = size == CardSize::Small;
    let texts: &[&str] = match stage {
        CardStage::Specify if small => &[include_str!("instructions/specify_small.md"), DEFECT],
        CardStage::Specify => &[
            include_str!("instructions/clarify.md"),
            include_str!("instructions/specify.md"),
            DEFECT,
        ],
        CardStage::Plan if small => &[include_str!("instructions/plan_small.md")],
        CardStage::Plan => &[include_str!("instructions/plan.md")],
        CardStage::Tasks => &[include_str!("instructions/tasks.md")],
        CardStage::Implement => &[include_str!("instructions/implement.md")],
        CardStage::Review => &[include_str!("instructions/review.md")],
        CardStage::Release | CardStage::Done => &[include_str!("instructions/release.md")],
    };
    texts.iter().map(|own| own.trim()).collect::<Vec<_>>().join("\n\n")
}

const DEFECT: &str = include_str!("instructions/specify_defect.md");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_cards_that_are_not_small_are_asked_about() {
        let asks = |size| {
            stage_run_instructions(CardStage::Specify, size).contains("```code-questions```")
        };
        assert!(!asks(CardSize::Small));
        assert!(asks(CardSize::Medium) && asks(CardSize::Large));
    }

    #[test]
    fn a_defect_is_understood_before_it_is_fixed_in_every_size() {
        for size in [CardSize::Small, CardSize::Medium, CardSize::Large] {
            let text = stage_run_instructions(CardStage::Specify, size);
            assert!(text.contains("## Test that proves it"), "{size:?}");
        }
    }
}
