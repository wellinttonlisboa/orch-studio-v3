//! Unit tests for orchestration flow tracks.

#[cfg(test)]
mod tests {
    use crate::board::{CardSize, CardStage, CardType, FlowTrack, HumanGate};

    fn track(card_type: CardType, card_size: CardSize) -> FlowTrack {
        FlowTrack::resolve(card_type, card_size)
    }

    fn active_tokens(card_type: CardType, card_size: CardSize) -> Vec<&'static str> {
        track(card_type, card_size).active_stages().into_iter().map(CardStage::as_str).collect()
    }

    #[test]
    fn all_nine_type_size_combinations_have_expected_active_counts() {
        let cases: [(CardType, CardSize, usize); 9] = [
            (CardType::Feature, CardSize::Small, 7),
            (CardType::Feature, CardSize::Medium, 8),
            (CardType::Feature, CardSize::Large, 9),
            (CardType::Bug, CardSize::Small, 7),
            (CardType::Bug, CardSize::Medium, 6),
            (CardType::Bug, CardSize::Large, 8),
            (CardType::Hotfix, CardSize::Small, 5),
            (CardType::Hotfix, CardSize::Medium, 5),
            (CardType::Hotfix, CardSize::Large, 5),
        ];
        for (card_type, card_size, expected_len) in cases {
            let active_len = track(card_type, card_size).active_stages().len();
            assert_eq!(
                active_len, expected_len,
                "active stage count for {card_type:?} {card_size:?}"
            );
        }
    }

    #[test]
    fn small_skips_analysis_and_test_design_for_feature_and_bug() {
        for card_type in [CardType::Feature, CardType::Bug] {
            let flow = track(card_type, CardSize::Small);
            assert!(!flow.is_stage_active(CardStage::Analysis));
            assert!(!flow.is_stage_active(CardStage::TestDesign));
            assert!(flow.is_stage_active(CardStage::Specify));
            assert!(flow.is_stage_active(CardStage::Tasks));
        }
    }

    #[test]
    fn hotfix_fast_track() {
        let flow = track(CardType::Hotfix, CardSize::Medium);
        assert_eq!(
            active_tokens(CardType::Hotfix, CardSize::Medium),
            vec!["specify", "implement", "review", "verdict", "release"]
        );
        assert_eq!(flow.extra_spec_artifacts(), &["postmortem.md"]);
    }

    #[test]
    fn the_next_stage_is_the_first_active_one_ahead() {
        let flow = track(CardType::Feature, CardSize::Small);
        assert_eq!(flow.next_stage(CardStage::Specify), Some(CardStage::Tasks));
        assert_eq!(flow.next_stage(CardStage::Analysis), Some(CardStage::Tasks), "skipped itself");
        assert_eq!(flow.next_stage(CardStage::Release), Some(CardStage::Done));
        assert_eq!(flow.next_stage(CardStage::Done), None);
    }

    #[test]
    fn gates_belong_to_a_stage_or_to_the_rollout() {
        let stages: Vec<_> = HumanGate::all_ordered().iter().map(|gate| gate.stage()).collect();
        let own = [CardStage::Specify, CardStage::Analysis, CardStage::Prompts, CardStage::Verdict];
        assert_eq!(stages[..4], own.map(Some));
        assert_eq!(stages[4..], [None, None]);
    }
}
