//! Merge requests of the project, and the cards whose branches they bring.

mod code_host;
mod error;
mod file_diff;
mod hosted_project;
mod merge_request_search;
mod merge_request_summary;
mod new_merge_request;
mod outgoing_file;
mod pipeline;
mod review_code;
mod review_thread;
mod whole_merge_request;

pub use code_host::CodeHost;
pub use error::MergeRequestError;
pub use file_diff::{DiffHunkLine, FileDiff};
pub use hosted_project::HostedProject;
pub use merge_request_search::{MergeRequestSearch, MergeRequestView};
pub use merge_request_summary::{Approvals, HostPerson, MergeRequestState, MergeRequestSummary};
pub use new_merge_request::NewMergeRequest;
pub use outgoing_file::{OutgoingFile, OutgoingFileKind};
pub use pipeline::{FailedJob, Pipeline, PipelineState};
pub use review_code::{MergeRequestActivity, MergeRequestCode, MergeRequestCommit};
pub use review_thread::{ReviewNote, ReviewThread, ThreadPlace};
pub use whole_merge_request::{MergeRequest, MergeRequestReviewer};
