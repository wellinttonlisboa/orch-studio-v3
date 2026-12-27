//! Merge request use cases.

mod agent_request;
mod ask_agent_about_commit;
mod ask_agent_about_merge_request;
mod bring_card_branch;
mod get_card_changes;
mod get_card_merge_request;
mod get_project_host;
mod list_merge_requests;
mod open_merge_request;
mod read_card_change;
mod read_merge_request;
mod read_merge_request_code;
mod save_host_key;
mod send_card_changes;

pub use agent_request::AgentRequest;
pub use ask_agent_about_commit::{AskAgentAboutCommitCommand, AskAgentAboutCommitHandler};
pub use ask_agent_about_merge_request::{
    AskAgentAboutMergeRequestCommand, AskAgentAboutMergeRequestHandler,
};
pub use bring_card_branch::BringCardBranchHandler;
pub use get_card_changes::{CardChanges, GetCardChangesHandler};
pub use get_card_merge_request::{CardMergeRequestQuery, GetCardMergeRequestHandler};
pub use get_project_host::{GetProjectHostHandler, ProjectHostView, SignIn};
pub use list_merge_requests::{
    FoundMergeRequest, ListMergeRequestsHandler, ListMergeRequestsOutput, ListMergeRequestsQuery,
};
pub use open_merge_request::{OpenMergeRequestCommand, OpenMergeRequestHandler};
pub use read_card_change::{ReadCardChangeHandler, ReadCardChangeQuery};
pub use read_merge_request::{MergeRequestDetails, ReadMergeRequestHandler, ReadMergeRequestQuery};
pub use read_merge_request_code::ReadMergeRequestCodeHandler;
pub use save_host_key::{SaveHostKeyCommand, SaveHostKeyHandler};
pub use send_card_changes::{AskedCommit, SendCardChangesCommand, SendCardChangesHandler};
