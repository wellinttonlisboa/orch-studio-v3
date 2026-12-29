//! Free-form agent session transport contracts.

mod agent_session_dto;
mod agent_session_message_dto;
mod copy_merge_dto;
mod create_session_checkpoint_body;
mod message_attachment_dto;
mod new_attachment_body;
mod queued_message_dto;
mod rewind_preview_dto;
mod rewind_session_body;
mod send_side_chat_body;
mod session_checkpoint_dto;
mod session_copy_dto;
mod side_chat_message_dto;

pub use agent_session_dto::AgentSessionDto;
pub use agent_session_message_dto::AgentSessionMessageDto;
pub use copy_merge_dto::{
    AskMergeBody, ChooseMergeBody, ConflictedFileDto, CopyMergeDto, MergeAnswerDto, MergeChoiceDto,
    MergeConflictDto, MergeProposalDto, MergeWorkDto, WholeConflictDto,
};
pub use create_session_checkpoint_body::CreateSessionCheckpointBody;
pub use message_attachment_dto::MessageAttachmentDto;
pub use new_attachment_body::NewAttachmentBody;
pub use queued_message_dto::QueuedMessageDto;
pub use rewind_preview_dto::{RewindFileChangeDto, RewindPreviewDto};
pub use rewind_session_body::RewindSessionBody;
pub use send_side_chat_body::SendSideChatBody;
pub use session_checkpoint_dto::SessionCheckpointDto;
pub use session_copy_dto::{CloseSessionCopyBody, SessionCopyChangesDto};
pub use side_chat_message_dto::SideChatMessageDto;
