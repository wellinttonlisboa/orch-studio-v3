//! SDD use cases.

/// Runs the constitution analyze gate for a card.
pub mod analyze_card_specs;
/// Lists spec-kit artifacts for a card.
pub mod list_card_specs;
/// Reads a single spec artifact.
pub mod read_card_spec_artifact;
/// Toggles a `tasks.md` checklist row.
pub mod toggle_card_spec_task;
/// Writes a single spec artifact.
pub mod write_card_spec_artifact;

pub use analyze_card_specs::{
    AnalyzeCardSpecsHandler, AnalyzeCardSpecsOutput, AnalyzeCardSpecsQuery,
};
pub use list_card_specs::{ListCardSpecsHandler, ListCardSpecsOutput, ListCardSpecsQuery};
pub use read_card_spec_artifact::{
    ReadCardSpecArtifactHandler, ReadCardSpecArtifactOutput, ReadCardSpecArtifactQuery,
};
pub use toggle_card_spec_task::{
    ToggleCardSpecTaskHandler, ToggleCardSpecTaskOutput, ToggleCardSpecTaskQuery,
};
pub use write_card_spec_artifact::{WriteCardSpecArtifactHandler, WriteCardSpecArtifactQuery};
