#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Application services, inbound use cases, and outbound ports.

pub mod agent;
#[allow(missing_docs)]
pub mod board;
pub mod doctor;
#[allow(missing_docs)]
pub mod git;
#[allow(missing_docs)]
pub mod knowledge;
pub mod project;
pub mod shared;
#[allow(missing_docs)]
pub mod sprints;
pub mod system;
#[allow(missing_docs)]
pub mod terminal;
