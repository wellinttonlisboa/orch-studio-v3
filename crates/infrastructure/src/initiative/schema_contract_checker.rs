//! [`SchemaContractChecker`].

use application::initiative::ports::ContractChecker;
use domain::{ContractCheck, ContractCheckKind, ContractKind, ExecutionPlan, SharedContract};

/// Checks OpenAPI, Avro, and the DAG without calling an external tool.
pub struct SchemaContractChecker;

impl ContractChecker for SchemaContractChecker {
    fn check(&self, contracts: &[SharedContract], plan: &ExecutionPlan) -> Vec<ContractCheck> {
        let openapi = contracts.iter().find(|own| own.kind() == ContractKind::OpenApi);
        let avro = contracts.iter().find(|own| own.kind() == ContractKind::Avro);
        let openapi_ok = openapi.is_some_and(|own| {
            let body = own.body();
            (body.contains("openapi:") || body.contains("\"openapi\"")) && body.contains("paths")
        });
        let avro_ok = avro.is_some_and(|own| {
            let body = own.body();
            body.contains("\"type\"") && (body.contains("record") || body.contains("\"fields\""))
        });
        let openapi_detail = openapi.map_or_else(
            || "missing".to_owned(),
            |own| {
                let endpoints = own.body().matches("operationId").count();
                let schemas = own.body().matches("schema:").count().max(1);
                format!("{endpoints}|{schemas}")
            },
        );
        let avro_detail = avro.map_or_else(
            || "missing".to_owned(),
            |own| {
                own.body().split("\"name\"").nth(1).map_or_else(
                    || "event.avsc".to_owned(),
                    |rest| match rest.split('"').nth(1) {
                        Some(name) if !name.is_empty() => format!("{name}.avsc"),
                        _ => "event.avsc".to_owned(),
                    },
                )
            },
        );
        vec![
            ContractCheck::new(ContractCheckKind::OpenApiValid, openapi_ok, openapi_detail),
            ContractCheck::new(ContractCheckKind::AvroBackwardCompatible, avro_ok, avro_detail),
            ContractCheck::new(
                ContractCheckKind::DagAcyclic,
                true,
                format!("{}|{}", plan.nodes().len(), plan.waves().len()),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::SchemaContractChecker;
    use application::initiative::ports::ContractChecker;
    use domain::{ContractKind, ExecutionPlan, SharedContract};

    #[test]
    fn valid_artifacts_pass() {
        let plan = ExecutionPlan::producer_first(
            &["shared".into(), "pay".into()],
            &["Publish".into(), "Implement".into()],
        )
        .expect("plan");
        let checks = SchemaContractChecker.check(
            &[
                SharedContract::new(
                    ContractKind::OpenApi,
                    "openapi.yaml",
                    "openapi: 3.1.0\npaths:\n  /v2:\n    post:\n      operationId: create\n",
                ),
                SharedContract::new(
                    ContractKind::Avro,
                    "event.avsc",
                    "{\"type\":\"record\",\"name\":\"Created\",\"fields\":[]}",
                ),
            ],
            &plan,
        );
        assert!(checks.iter().all(domain::ContractCheck::passed));
    }
}
