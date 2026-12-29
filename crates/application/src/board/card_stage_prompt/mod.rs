//! Card stage agent prompt construction (pure application logic).

mod answered_qa_entry;
mod build_card_stage_prompt;
mod card_stage_prompt_context;
mod check_run_instructions;
mod prompt_document;
mod stage_documents;
mod stage_run_instructions;
mod task_guidance;

pub use answered_qa_entry::AnsweredQaEntry;
pub use build_card_stage_prompt::build_card_stage_prompt;
pub use card_stage_prompt_context::CardStagePromptContext;
pub use check_run_instructions::check_run_instructions;
pub use prompt_document::PromptDocument;
pub use stage_documents::{CONTRACTS, reads_contracts, stage_documents};
pub use stage_run_instructions::stage_run_instructions;
pub use task_guidance::TaskGuidance;
