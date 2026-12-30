//! [`CliContractPlanner`].

use std::path::Path;
use std::process::Stdio;

use application::initiative::PlannedContract;
use application::initiative::ports::{ContractPlanner, ContractStore};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ContractKind, ExecutionPlan, Initiative, SharedContract};
use tokio::process::Command;

/// Planning agent: asks the CLI to write the contract, then reads the files.
pub struct CliContractPlanner {
    store: std::sync::Arc<dyn ContractStore>,
}

impl CliContractPlanner {
    /// Planner that writes into the contract store.
    #[must_use]
    pub fn new(store: std::sync::Arc<dyn ContractStore>) -> Self {
        Self { store }
    }
}

fn prompt_of(initiative: &Initiative, output_dir: &str) -> String {
    format!(
        "CODE_STUDIO_INITIATIVE_PLAN\nWrite the shared contract for this initiative into {output_dir}.\n\
         Create openapi.yaml (OpenAPI 3.1), event.avsc (Avro record), types.ts, and plan.json \
         with one card per repository, producer first.\n\
         Members, producer first: {}\nTitle: {}\nRequest:\n{}\nDo not change any repository.",
        initiative.project_ids().join(", "),
        initiative.title(),
        initiative.prompt()
    )
}

async fn run_cli(provider: &str, cwd: &Path, prompt: &str) {
    let program = match provider {
        "cursor_cli" => "agent",
        _ => "claude",
    };
    let mut command = Command::new(program);
    command
        .arg("-p")
        .arg(prompt)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let _ = command.status().await;
}

fn fallback_contracts(initiative: &Initiative) -> Vec<SharedContract> {
    let title = initiative.title();
    vec![
        SharedContract::new(
            ContractKind::OpenApi,
            "contracts/openapi.yaml",
            format!(
                "openapi: 3.1.0\ninfo:\n  title: {title}\n  version: 1.0.0\npaths:\n  /v2/change:\n    post:\n      operationId: applyChange\n      summary: {title}\n      responses:\n        '201':\n          description: created\n"
            ),
        ),
        SharedContract::new(
            ContractKind::Avro,
            "contracts/event.avsc",
            "{\"type\":\"record\",\"name\":\"ChangeCreated\",\"fields\":[{\"name\":\"id\",\"type\":\"string\"}]}",
        ),
        SharedContract::new(
            ContractKind::Types,
            "contracts/types.ts",
            "export type Change = { id: string };\n",
        ),
    ]
}

#[async_trait]
impl ContractPlanner for CliContractPlanner {
    async fn plan(
        &self,
        initiative: &Initiative,
        output_dir: &str,
    ) -> Result<PlannedContract, PortError> {
        tokio::fs::create_dir_all(output_dir)
            .await
            .map_err(|e| PortError::Io(format!("plan dir: {e}")))?;
        run_cli(
            initiative.provider_slug(),
            Path::new(output_dir),
            &prompt_of(initiative, output_dir),
        )
        .await;
        let mut contracts = self.store.read(initiative.id()).await?;
        if contracts.is_empty() {
            contracts = fallback_contracts(initiative);
            self.store.write(initiative.id(), &contracts).await?;
        }
        let titles: Vec<String> = initiative
            .project_ids()
            .iter()
            .enumerate()
            .map(|(index, id)| {
                if index == 0 {
                    format!("Publish {} contract and types", initiative.title())
                } else {
                    format!("Implement {} in {id}", initiative.title())
                }
            })
            .collect();
        let plan = ExecutionPlan::producer_first(initiative.project_ids(), &titles)
            .map_err(PortError::rejected)?;
        Ok(PlannedContract { contracts, plan })
    }
}
