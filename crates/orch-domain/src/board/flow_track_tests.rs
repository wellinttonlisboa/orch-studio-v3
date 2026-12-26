//! Unit tests for orchestration flow tracks.

#[cfg(test)]
mod tests {
    use crate::board::{Card, CardId};
    use crate::board::{CardPhase, CardSize, CardType, FlowTrack, HumanGate, RestoreCardParams};

    fn track(card_type: CardType, card_size: CardSize) -> FlowTrack {
        FlowTrack::resolve(card_type, card_size)
    }

    fn active_tokens(card_type: CardType, card_size: CardSize) -> Vec<&'static str> {
        track(card_type, card_size).active_phases().into_iter().map(CardPhase::as_str).collect()
    }

    #[test]
    fn all_nine_type_size_combinations_have_expected_active_counts() {
        let cases: [(CardType, CardSize, usize); 9] = [
            (CardType::Feature, CardSize::Small, 8),
            (CardType::Feature, CardSize::Medium, 9),
            (CardType::Feature, CardSize::Large, 10),
            (CardType::Bug, CardSize::Small, 8),
            (CardType::Bug, CardSize::Medium, 7),
            (CardType::Bug, CardSize::Large, 9),
            (CardType::Hotfix, CardSize::Small, 6),
            (CardType::Hotfix, CardSize::Medium, 6),
            (CardType::Hotfix, CardSize::Large, 6),
        ];
        for (card_type, card_size, expected_len) in cases {
            let active_len = track(card_type, card_size).active_phases().len();
            assert_eq!(
                active_len, expected_len,
                "active phase count for {card_type:?} {card_size:?}"
            );
        }
    }

    #[test]
    fn small_skips_analysis_and_test_design_for_feature_and_bug() {
        for card_type in [CardType::Feature, CardType::Bug] {
            let flow = track(card_type, CardSize::Small);
            assert!(!flow.is_phase_active(CardPhase::Analysis));
            assert!(!flow.is_phase_active(CardPhase::TestDesign));
            assert!(flow.is_phase_active(CardPhase::Specify));
            assert!(flow.is_phase_active(CardPhase::Tasks));
        }
    }

    #[test]
    fn hotfix_fast_track_phases() {
        let flow = track(CardType::Hotfix, CardSize::Medium);
        assert_eq!(
            active_tokens(CardType::Hotfix, CardSize::Medium),
            vec!["specify", "implement", "review", "verdict", "homolog", "production"]
        );
        assert_eq!(flow.extra_spec_artifacts(), &["postmortem.md"]);
    }

    #[test]
    fn six_human_gates_exist_and_map_to_active_phases() {
        assert_eq!(HumanGate::all_ordered().len(), 6);
        let mut seen = Vec::new();
        for gate in HumanGate::all_ordered() {
            let phase = CardPhase::all_ordered()
                .iter()
                .find(|phase| phase.human_gate() == Some(*gate))
                .expect("gate maps to phase");
            seen.push((*phase, *gate));
        }
        assert_eq!(seen.len(), 6);
    }

    #[test]
    fn artifact_paths_for_key_phases() {
        assert_eq!(CardPhase::Specify.artifact_relative_path(), Some("spec.md"));
        assert_eq!(CardPhase::Tasks.artifact_relative_path(), Some("tasks.md"));
        assert_eq!(CardPhase::Prompts.artifact_relative_path(), Some("prompts/"));
        assert_eq!(CardPhase::Review.artifact_relative_path(), Some("review.md"));
        assert_eq!(CardPhase::Homolog.artifact_relative_path(), Some("release.md"));
    }

    #[test]
    fn next_active_phase_walks_track() {
        let flow = track(CardType::Feature, CardSize::Small);
        assert_eq!(flow.next_active_phase(CardPhase::Specify), Some(CardPhase::Tasks));
        assert_eq!(flow.next_active_phase(CardPhase::Homolog), Some(CardPhase::Production));
        assert_eq!(flow.next_active_phase(CardPhase::Production), None);
    }

    #[test]
    fn restore_accepts_skipped_phase_from_storage() {
        let mut card = Card::restore(RestoreCardParams {
            id: CardId::new("legacy").expect("id"),
            title: "Legacy".to_owned(),
            description: String::new(),
            status: crate::board::CardStatus::Waiting,
            approved_gates: crate::board::ApprovedHumanGates::new(),
            card_type: CardType::Feature,
            card_size: CardSize::Small,
            phase: CardPhase::Analysis,
            sprint_id: None,
            spec_dir: ".orch-v3/specs/legacy".to_owned(),
            owner_handle: None,
            label_ids: Vec::new(),
        })
        .expect("restore");
        assert_eq!(card.phase(), CardPhase::Analysis);
        assert!(card.set_phase(CardPhase::Analysis).is_err());
    }
}
