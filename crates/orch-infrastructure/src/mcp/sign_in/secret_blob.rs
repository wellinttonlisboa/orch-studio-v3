//! Small structures kept whole in the vault.

use orch_application::shared::ports::PortError;
use orch_application::vault::ports::SecretStorePort;
use orch_domain::{SecretKey, SecretRef, SecretScope};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

/// Place of what is kept about `subject`. These entries have no metadata: they are not secrets
/// a person manages, so the vault screen does not list them.
pub fn place(kind: &str, subject: &str) -> Result<SecretRef, PortError> {
    let digest = format!("{:X}", Sha256::digest(subject));
    let key = SecretKey::new(format!("ORCH_{kind}_{}", &digest[..24]))
        .map_err(|error| PortError::Repository(error.to_string()))?;
    Ok(SecretRef::new(SecretScope::Global, key))
}

pub async fn load<T: DeserializeOwned>(
    store: &dyn SecretStorePort,
    place: &SecretRef,
) -> Result<Option<T>, PortError> {
    let bytes = store.get(place).await?;
    Ok(bytes.and_then(|bytes| serde_json::from_slice(&bytes).ok()))
}

pub async fn save<T: Serialize + Sync>(
    store: &dyn SecretStorePort,
    place: &SecretRef,
    value: &T,
) -> Result<(), PortError> {
    let bytes =
        serde_json::to_vec(value).map_err(|error| PortError::Repository(error.to_string()))?;
    store.put(place, &bytes).await
}
