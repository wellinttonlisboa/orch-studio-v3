//! Upsert secret use case.

use crate::shared::ports::{Clock, PortError, domain_unix_ms};
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};
use orch_domain::{AgentProfileSlug, SecretKey, SecretMetadata, SecretRef, SecretScope};
use std::fmt;

/// Stores secret bytes and metadata together.
pub struct UpsertSecretQuery {
    /// Vault partition.
    pub scope: SecretScope,
    /// Secret key.
    pub key: SecretKey,
    /// Human label.
    pub label: String,
    /// Optional description.
    pub description: Option<String>,
    /// Profiles allowed to resolve server-side.
    pub allowed_agent_profile_slugs: Vec<AgentProfileSlug>,
    /// Raw secret bytes when rotating; `None` keeps the existing stored value.
    pub value: Option<Vec<u8>>,
}

impl fmt::Debug for UpsertSecretQuery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UpsertSecretQuery")
            .field("scope", &self.scope)
            .field("key", &self.key)
            .field("label", &self.label)
            .field("description", &self.description)
            .field("allowed_agent_profile_slugs", &self.allowed_agent_profile_slugs)
            .field("value", &self.value.as_ref().map(|_| "[REDACTED]"))
            .finish()
    }
}

/// Saved vault metadata (value stays in the secret store).
pub struct UpsertSecretOutput {
    /// Persisted metadata row.
    pub metadata: SecretMetadata,
}

/// Writes secret bytes to the OS vault and metadata to SQLite.
pub struct UpsertSecretHandler<'a> {
    store: &'a dyn SecretStorePort,
    metadata: &'a dyn SecretMetadataRepository,
    clock: &'a dyn Clock,
}

impl<'a> UpsertSecretHandler<'a> {
    /// Creates the handler.
    pub const fn new(
        store: &'a dyn SecretStorePort,
        metadata: &'a dyn SecretMetadataRepository,
        clock: &'a dyn Clock,
    ) -> Self {
        Self { store, metadata, clock }
    }

    /// Upserts metadata and secret bytes.
    pub async fn handle(&self, query: UpsertSecretQuery) -> Result<UpsertSecretOutput, PortError> {
        let reference = SecretRef::new(query.scope.clone(), query.key.clone());
        let existing = self.metadata.find(&query.scope, &query.key).await?;

        let rotate = query.value.as_ref().is_some_and(|bytes| !bytes.is_empty());

        match (existing.is_some(), rotate) {
            (false, false) => {
                return Err(PortError::Validation(
                    "secret value is required when creating a new vault entry".into(),
                ));
            }
            (true, false) => {}
            (_, true) => {
                if let Some(value) = query.value.as_ref() {
                    self.store.put(&reference, value).await?;
                }
            }
        }

        let now = domain_unix_ms(self.clock)?;
        let saved = if let Some(mut row) = existing {
            row.update_details(
                query.label,
                query.description,
                query.allowed_agent_profile_slugs,
                now,
            );
            row
        } else {
            SecretMetadata::new(
                query.scope,
                query.key,
                query.label,
                query.description,
                query.allowed_agent_profile_slugs,
                now,
            )
        };
        self.metadata.save(&saved).await?;
        Ok(UpsertSecretOutput { metadata: saved })
    }
}

#[cfg(test)]
#[allow(clippy::significant_drop_tightening)]
mod tests {
    use orch_domain::{AgentProfileSlug, SecretKey, SecretMetadata, SecretRef, SecretScope};

    use super::*;
    use crate::shared::ports::Clock;
    use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

    struct FixedClock(u64);

    impl Clock for FixedClock {
        fn now_rfc3339(&self) -> String {
            "1970-01-01T00:00:00Z".into()
        }

        fn unix_millis(&self) -> u64 {
            self.0
        }
    }

    struct MemMetadata {
        rows: tokio::sync::Mutex<Vec<SecretMetadata>>,
    }

    #[async_trait::async_trait]
    impl SecretMetadataRepository for MemMetadata {
        async fn list(&self, _scope: &SecretScope) -> Result<Vec<SecretMetadata>, PortError> {
            Ok(vec![])
        }

        async fn find(
            &self,
            scope: &SecretScope,
            key: &SecretKey,
        ) -> Result<Option<SecretMetadata>, PortError> {
            let rows = self.rows.lock().await;
            Ok(rows.iter().find(|m| m.scope() == scope && m.key() == key).cloned())
        }

        async fn save(&self, metadata: &SecretMetadata) -> Result<(), PortError> {
            let mut rows = self.rows.lock().await;
            if let Some(slot) =
                rows.iter_mut().find(|m| m.scope() == metadata.scope() && m.key() == metadata.key())
            {
                *slot = metadata.clone();
            } else {
                rows.push(metadata.clone());
            }
            Ok(())
        }

        async fn list_every(&self) -> Result<Vec<SecretMetadata>, PortError> {
            Ok(self.rows.lock().await.clone())
        }

        async fn delete(&self, _scope: &SecretScope, _key: &SecretKey) -> Result<(), PortError> {
            Ok(())
        }

        async fn count_for_project(
            &self,
            _project_id: &orch_domain::ProjectId,
        ) -> Result<u32, PortError> {
            Ok(0)
        }

        async fn count_global(&self) -> Result<u32, PortError> {
            Ok(0)
        }
    }

    struct MemStore {
        bytes: tokio::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>,
    }

    #[async_trait::async_trait]
    impl SecretStorePort for MemStore {
        async fn put(&self, reference: &SecretRef, value: &[u8]) -> Result<(), PortError> {
            self.bytes.lock().await.insert(reference.canonical(), value.to_vec());
            Ok(())
        }

        async fn get(&self, reference: &SecretRef) -> Result<Option<Vec<u8>>, PortError> {
            Ok(self.bytes.lock().await.get(&reference.canonical()).cloned())
        }

        async fn delete(&self, reference: &SecretRef) -> Result<(), PortError> {
            self.bytes.lock().await.remove(&reference.canonical());
            Ok(())
        }

        fn backend_kind(&self) -> orch_domain::VaultBackendKind {
            orch_domain::VaultBackendKind::EncryptedLocalFallback
        }
    }

    #[tokio::test]
    async fn metadata_only_update_preserves_secret_bytes() {
        let store = MemStore { bytes: tokio::sync::Mutex::new(std::collections::HashMap::new()) };
        let metadata = MemMetadata { rows: tokio::sync::Mutex::new(vec![]) };
        let clock = FixedClock(100);
        let handler = UpsertSecretHandler::new(&store, &metadata, &clock);

        let scope = SecretScope::Global;
        let key = SecretKey::new("OPENAI_API_KEY").expect("key");
        let slug = AgentProfileSlug::new("implementer").expect("slug");

        handler
            .handle(UpsertSecretQuery {
                scope: scope.clone(),
                key: key.clone(),
                label: "OpenAI".into(),
                description: None,
                allowed_agent_profile_slugs: vec![slug.clone()],
                value: Some(b"sk-live".to_vec()),
            })
            .await
            .expect("create");

        handler
            .handle(UpsertSecretQuery {
                scope: scope.clone(),
                key: key.clone(),
                label: "OpenAI v2".into(),
                description: Some("rotated label only".into()),
                allowed_agent_profile_slugs: vec![slug],
                value: None,
            })
            .await
            .expect("metadata update");

        let reference = SecretRef::new(scope, key);
        let loaded = store.get(&reference).await.expect("get").expect("bytes");
        assert_eq!(loaded, b"sk-live");
    }
}
