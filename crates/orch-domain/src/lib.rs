#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! # Orch Domain
//!
//! Core domain model for Orch Studio. This crate performs **no I/O**, has **no async runtime**,
//! and depends only on standard library plus lightweight pure-Rust utilities.

mod agent;
mod card;
mod error;
mod ids;
mod project;

pub use agent::{AgentCapabilities, AgentKind};
pub use card::{Card, CardStatus};
pub use error::DomainError;
pub use ids::{CardId, ProjectId};
pub use project::{Project, ProjectPath};
