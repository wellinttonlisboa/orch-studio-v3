//! Agent outbound adapters.

pub mod adapters;
pub(crate) mod detector;
mod registry;

pub use registry::BuiltinAgentRegistry;
