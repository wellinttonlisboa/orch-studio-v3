//! [`ContractChecker`].

use domain::{ContractCheck, ExecutionPlan, SharedContract};

/// Checks a drafted contract.
pub trait ContractChecker: Send + Sync {
    /// OpenAPI, Avro, and DAG checks.
    fn check(&self, contracts: &[SharedContract], plan: &ExecutionPlan) -> Vec<ContractCheck>;
}
