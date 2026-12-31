//! [`FsContractStore`].

use std::path::{Path, PathBuf};

use application::initiative::ports::ContractStore;
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{ContractKind, InitiativeId, SharedContract};

/// Contract files under `config_dir/initiatives/INIT-n/`.
pub struct FsContractStore {
    root: PathBuf,
}

impl FsContractStore {
    /// Store in the configuration folder.
    #[must_use]
    pub fn new(config_dir: &Path) -> Self {
        Self { root: config_dir.join("initiatives") }
    }

    fn dir(&self, id: &InitiativeId) -> PathBuf {
        self.root.join(id.as_str())
    }
}

fn kind_of(path: &str) -> ContractKind {
    let file = Path::new(path);
    if file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("avsc")) || path.contains("avro")
    {
        ContractKind::Avro
    } else if file.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("ts"))
        || path.contains("types")
    {
        ContractKind::Types
    } else {
        ContractKind::OpenApi
    }
}

#[async_trait]
impl ContractStore for FsContractStore {
    async fn output_dir(&self, id: &InitiativeId) -> Result<String, PortError> {
        let dir = self.dir(id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Io(format!("initiative contracts: {e}")))?;
        Ok(dir.to_string_lossy().into_owned())
    }

    async fn read(&self, id: &InitiativeId) -> Result<Vec<SharedContract>, PortError> {
        let dir = self.dir(id);
        let mut contracts = Vec::new();
        let mut entries = match tokio::fs::read_dir(&dir).await {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(PortError::Io(format!("read contracts: {error}"))),
        };
        while let Some(entry) =
            entries.next_entry().await.map_err(|e| PortError::Io(format!("read contracts: {e}")))?
        {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "plan.json" {
                continue;
            }
            let body = tokio::fs::read_to_string(&path)
                .await
                .map_err(|e| PortError::Io(format!("read contract: {e}")))?;
            contracts.push(SharedContract::new(kind_of(&name), format!("contracts/{name}"), body));
        }
        contracts.sort_by(|left, right| left.path().cmp(right.path()));
        Ok(contracts)
    }

    async fn write(
        &self,
        id: &InitiativeId,
        contracts: &[SharedContract],
    ) -> Result<(), PortError> {
        let dir = self.dir(id);
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| PortError::Io(format!("initiative contracts: {e}")))?;
        for contract in contracts {
            let name = Path::new(contract.path()).file_name().map_or_else(
                || "contract.txt".to_owned(),
                |own| own.to_string_lossy().into_owned(),
            );
            tokio::fs::write(dir.join(name), contract.body())
                .await
                .map_err(|e| PortError::Io(format!("write contract: {e}")))?;
        }
        Ok(())
    }
}
