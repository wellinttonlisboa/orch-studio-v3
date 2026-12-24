//! Board outbound adapters.

mod file_card_spec_scaffolder;
pub mod persistence;

pub use file_card_spec_scaffolder::FileCardSpecScaffolder;
pub use persistence::FileBoardRepository;
