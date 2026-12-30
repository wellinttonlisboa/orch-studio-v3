//! Registry adapters.

mod content_digest;
mod file_registry_catalog;
mod file_registry_lock_store;
mod file_registry_override_store;
mod file_registry_pin_store;
mod fs_registry_item_source;
mod fs_registry_materializer;
mod git_command;
mod git_registry_cache;
mod managed_section;
mod parse_frontmatter;
mod parse_registry_manifest;

#[cfg(test)]
mod git_registry_cache_test;

pub use file_registry_catalog::FileRegistryCatalog;
pub use file_registry_lock_store::FileRegistryLockStore;
pub use file_registry_override_store::FileRegistryOverrideStore;
pub use file_registry_pin_store::FileRegistryPinStore;
pub use fs_registry_item_source::FsRegistryItemSource;
pub use fs_registry_materializer::FsRegistryMaterializer;
pub use git_registry_cache::GitRegistryCache;
