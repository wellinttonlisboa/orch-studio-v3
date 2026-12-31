#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Application services, inbound use cases, and outbound ports.

pub mod activity;
pub mod agent;
pub mod agent_profile;
#[allow(missing_docs)]
pub mod agent_run;
pub mod agent_session;
pub mod agent_update;
pub mod api_access;
/// Event triggers, scheduled routines, and automation runs.
pub mod automations;
#[allow(missing_docs)]
pub mod board;
/// Git actions of a card worktree.
pub mod card_git;
pub mod devices;
pub mod doctor;
pub mod flow;
#[allow(missing_docs)]
pub mod git;
pub mod initiative;
pub mod issue;
pub mod journal;
pub mod knowledge;
pub mod mcp;
/// Merge requests of the project.
pub mod merge_request;
pub mod notifications;
pub mod overview;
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
/// Deterministic pre/post stage hook use cases and ports.
pub mod stage_hook;
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
pub mod usage;
pub mod vault;
/// Bounded verification gate CRUD, runs, and runner port.
pub mod verification;
pub mod workspace;
pub mod worktree;
