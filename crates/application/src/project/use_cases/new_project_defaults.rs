//! What is done with new projects: [`GetNewProjectDefaultsHandler`] and
//! [`SaveNewProjectDefaultsHandler`].

use domain::NewProjectDefaults;

use crate::project::ports::NewProjectDefaultsStore;
use crate::shared::ports::PortError;

/// Reads it.
pub struct GetNewProjectDefaultsHandler<'a> {
    store: &'a dyn NewProjectDefaultsStore,
}

impl<'a> GetNewProjectDefaultsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(store: &'a dyn NewProjectDefaultsStore) -> Self {
        Self { store }
    }

    /// Runs the use case.
    pub async fn handle(&self) -> Result<NewProjectDefaults, PortError> {
        self.store.load().await
    }
}

/// Changes it.
pub struct SaveNewProjectDefaultsHandler<'a> {
    store: &'a dyn NewProjectDefaultsStore,
}

impl<'a> SaveNewProjectDefaultsHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(store: &'a dyn NewProjectDefaultsStore) -> Self {
        Self { store }
    }

    /// Runs the use case.
    pub async fn handle(&self, defaults: NewProjectDefaults) -> Result<(), PortError> {
        self.store.save(defaults).await
    }
}
