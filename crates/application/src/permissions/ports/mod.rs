//! Outbound ports for interactive permissions.

mod interactive_approval_repository;
mod session_permission_grant_store;

pub use interactive_approval_repository::InteractiveApprovalRepository;
pub use session_permission_grant_store::SessionPermissionGrantStore;
