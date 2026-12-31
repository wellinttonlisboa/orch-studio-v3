//! Serializable v3 API / IPC contracts and domain mappers.

// Only the program that writes the TypeScript needs them.
#[cfg(feature = "export-bindings")]
use specta_serde as _;
#[cfg(feature = "export-bindings")]
use specta_typescript as _;
#[cfg(feature = "export-bindings")]
use specta_util as _;

/// Live activity events.
pub mod activity;
/// Agent detection DTOs.
pub mod agent;
/// Agent profile and provider catalog DTOs.
pub mod agent_profile;
/// Wire types of the work of agents.
#[allow(missing_docs)]
pub mod agent_run;
/// Free-form agent session DTOs.
pub mod agent_session;
/// Newer versions of the agent CLIs.
pub mod agent_update;
/// Automation triggers, routines, and run history DTOs.
pub mod automations;
#[allow(missing_docs)]
pub mod board;
/// Git of a card worktree.
pub mod card_git;
/// Doctor DTOs.
pub mod devices;
pub mod doctor;
pub mod flow;
#[allow(missing_docs)]
pub mod git;
/// Initiative DTOs.
pub mod initiative;
/// Issues of a tracker.
pub mod issue;
pub mod journal;
pub mod knowledge;
/// MCP server DTOs.
pub mod mcp;
/// Merge requests of a project.
pub mod merge_request;
/// Attention feed DTOs.
pub mod notifications;
pub mod overview;
/// Interactive permission approval DTOs.
pub mod permissions;
/// Project DTOs.
pub mod project;
/// Actions of the projects.
pub mod project_action;
/// Project file browser DTOs.
pub mod project_files;
/// Provider spend and quota DTOs.
/// Quality metrics DTOs.
pub mod quality;
/// Workspace SQLite read-model DTOs.
pub mod read_model;
/// Central registry DTOs.
pub mod registry;
/// Requests that wait for a plan.
pub mod request_queue;
/// Spec-driven development DTOs.
pub mod sdd;
/// Settings DTOs.
pub mod settings;
/// Skills DTOs.
pub mod skills;
pub mod sprints;
/// Stage hook wire types for HTTP and IPC.
pub mod stage_hook;
/// System health DTOs.
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
/// Vault metadata DTOs.
pub mod usage;
pub mod vault;
/// Verification gate and run wire types for HTTP and IPC.
pub mod verification;
/// Workspaces that group projects.
pub mod workspace;
pub mod worktree;

#[doc(hidden)]
pub mod specta_export;
