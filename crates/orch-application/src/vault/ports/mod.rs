//! Vault outbound ports.

mod secret_metadata_repository;
mod secret_store_port;

pub use secret_metadata_repository::SecretMetadataRepository;
pub use secret_store_port::SecretStorePort;
