#![forbid(unsafe_code)]
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! Application services, inbound use cases, and outbound ports.

pub mod agent;
pub mod project;
pub mod shared;
pub mod system;
