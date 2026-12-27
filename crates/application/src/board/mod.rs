//! Board bounded context application services.

mod card_stage_change;
pub mod card_stage_prompt;
pub mod ports;
pub mod situation;
pub mod use_cases;

pub use card_stage_change::CardStageChange;
