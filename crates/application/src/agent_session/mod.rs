//! Free-form agent session use cases and outbound ports.

mod agent_session_standing;
mod attachment_reader;
mod conversation_locks;
mod conversation_turns;
mod new_attachment;
/// Outbound ports for agent session persistence and turns.
pub mod ports;
mod project_of_session;
mod session_with_copy;
/// Use cases for agent session lifecycle.
pub mod use_cases;

pub use agent_session_standing::AgentSessionStanding;
pub use attachment_reader::AttachmentReader;
pub use conversation_locks::ConversationLocks;
pub use conversation_turns::ConversationTurns;
pub use new_attachment::NewAttachment;
