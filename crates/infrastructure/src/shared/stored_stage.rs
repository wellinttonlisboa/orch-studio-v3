//! Stages as the files of a project tell them.

use domain::CardStage;

/// Stage of a token in a file. The team shares these files, and one written when there were nine
/// stages still says what became of each: it gets the new names when it is saved.
pub fn stored_stage(token: &str) -> Option<CardStage> {
    CardStage::from_str_token(token).or(match token {
        "analysis" | "test_design" => Some(CardStage::Plan),
        "prompts" => Some(CardStage::Tasks),
        "verdict" => Some(CardStage::Review),
        _ => None,
    })
}

/// The same, for what attaches to a stage with work to do.
pub fn stored_work_stage(token: &str) -> Option<CardStage> {
    stored_stage(token).filter(|stage| *stage != CardStage::Done)
}
