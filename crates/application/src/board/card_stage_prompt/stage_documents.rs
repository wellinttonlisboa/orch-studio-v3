//! Which documents of the card the agent reads in each stage.

use domain::CardStage;

/// Folder with a document for each interface.
pub const CONTRACTS: &str = "contracts/";

const DESIGN: [&str; 5] = ["spec.md", "plan.md", "research.md", "data-model.md", "quickstart.md"];
const ALL: [&str; 6] =
    ["spec.md", "plan.md", "research.md", "data-model.md", "quickstart.md", "tasks.md"];

/// Names of the documents, in the order they are read. A stage also reads its own, to go on from
/// what is written.
#[must_use]
pub const fn stage_documents(stage: CardStage) -> &'static [&'static str] {
    match stage {
        CardStage::Specify => &["spec.md"],
        CardStage::Plan => &DESIGN,
        CardStage::Tasks | CardStage::Implement => &ALL,
        CardStage::Review => {
            &["spec.md", "plan.md", "data-model.md", "quickstart.md", "tasks.md", "review.md"]
        }
        CardStage::Release | CardStage::Done => &["spec.md", "tasks.md", "review.md", "release.md"],
    }
}

/// Whether the interfaces matter in a stage.
#[must_use]
pub const fn reads_contracts(stage: CardStage) -> bool {
    matches!(stage, CardStage::Plan | CardStage::Tasks | CardStage::Implement | CardStage::Review)
}
