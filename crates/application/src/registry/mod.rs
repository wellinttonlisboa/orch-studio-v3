//! Central registry application slice.

pub mod ports;
#[cfg(test)]
mod registry_use_cases_test;
mod registry_workspace;
pub mod use_cases;

pub use registry_workspace::RegistryWorkspace;
