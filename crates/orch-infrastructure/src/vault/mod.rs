//! Native OS vault adapters.

mod composite_secret_store;
mod sqlite_secret_metadata_repository;

pub use composite_secret_store::CompositeSecretStore;
pub use sqlite_secret_metadata_repository::SqliteSecretMetadataRepository;
