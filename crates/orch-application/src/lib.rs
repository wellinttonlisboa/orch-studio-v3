#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Application services, inbound use cases, and outbound ports.

pub mod agent;
#[allow(missing_docs)]
pub mod board;
pub mod devices;
pub mod doctor;
pub mod flow;
#[allow(missing_docs)]
pub mod git;
pub mod knowledge;
pub mod mcp;
pub mod notifications;
pub mod project;
pub mod quality;
pub mod rag;
pub mod read_model;
pub mod settings;
pub mod shared;
pub mod skills;
pub mod sprints;
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
pub mod worktree;
