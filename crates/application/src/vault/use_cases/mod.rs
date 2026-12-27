//! Vault metadata and secret storage use case handlers.

mod count_vault_secrets_for_hub;
mod delete_secret;
mod get_vault_status;
mod list_secret_metadata;
mod upsert_secret;

pub use count_vault_secrets_for_hub::{
    CountVaultSecretsForHubHandler, CountVaultSecretsForHubOutput, CountVaultSecretsForHubQuery,
};
pub use delete_secret::{DeleteSecretHandler, DeleteSecretQuery};
pub use get_vault_status::{GetVaultStatusHandler, GetVaultStatusOutput, GetVaultStatusQuery};
pub use list_secret_metadata::{
    ListSecretMetadataHandler, ListSecretMetadataOutput, ListSecretMetadataQuery,
};
pub use upsert_secret::{UpsertSecretHandler, UpsertSecretOutput, UpsertSecretQuery};
