//! System bounded context: Code Studio on the computer of the person.

mod command_name;
mod command_state;
mod error;

pub use command_name::CommandName;
pub use command_state::CommandState;
pub use error::SystemError;
