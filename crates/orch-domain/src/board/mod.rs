//! Board bounded context.

#[path = "board.rs"]
mod aggregate;
mod card;
mod card_id;
mod card_status;
mod card_status_transition;
mod error;

pub use aggregate::Board;
pub use card::Card;
pub use card_id::CardId;
pub use card_status::CardStatus;
pub use error::BoardError;
