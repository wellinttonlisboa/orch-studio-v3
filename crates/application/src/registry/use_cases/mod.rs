//! Registry use cases.

mod add_registry;
mod apply_registry_sync;
mod get_registry_overview;
mod list_registries;
mod materialize_registry;
mod override_registry_item;
mod pin_registry_item;
mod preview_registry_sync;
mod remove_registry;
mod trust_registry_executables;

pub use add_registry::{AddRegistryHandler, AddRegistryQuery};
pub use apply_registry_sync::{ApplyRegistrySyncHandler, ApplyRegistrySyncQuery};
pub use get_registry_overview::{GetRegistryOverviewHandler, GetRegistryOverviewQuery};
pub use list_registries::ListRegistriesHandler;
pub use materialize_registry::{MaterializeRegistryHandler, MaterializeRegistryQuery};
pub use override_registry_item::{OverrideRegistryItemHandler, OverrideRegistryItemQuery};
pub use pin_registry_item::{PinRegistryItemHandler, PinRegistryItemQuery};
pub use preview_registry_sync::{PreviewRegistrySyncHandler, PreviewRegistrySyncQuery};
pub use remove_registry::{RemoveRegistryHandler, RemoveRegistryQuery};
pub use trust_registry_executables::{
    TrustRegistryExecutablesHandler, TrustRegistryExecutablesQuery,
};
