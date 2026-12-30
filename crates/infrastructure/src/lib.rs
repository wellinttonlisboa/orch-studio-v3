//! Outbound adapters (composition root in `bootstrap`).

#![allow(missing_docs)]

pub mod activity;
pub mod agent;
pub mod agent_profile;
pub mod agent_run;
pub mod agent_session;
/// Newer versions of the agent CLIs.
pub mod agent_update;
pub mod automations;
pub mod board;
pub mod devices;
pub mod doctor;
pub mod flow;
pub mod git;
pub mod initiative;
pub mod issue;
pub mod journal;
pub mod knowledge;
pub mod mcp;
pub mod merge_request;
pub mod notifications;
pub mod permissions;
pub mod project;
pub mod project_action;
pub mod project_files;
pub mod quality;
pub mod read_model;
pub mod registry;
pub mod request_queue;
pub mod sdd;
pub mod settings;
pub mod shared;
pub mod skills;
pub mod sprints;
pub mod stage_hook;
pub mod system;
pub mod terminal;
pub mod usage;
pub mod vault;
pub mod verification;
pub mod workspace;
pub mod worktree;
