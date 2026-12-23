//! [`GetReadModelStatusHandler`].

use super::output::GetReadModelStatusOutput;
use super::query::GetReadModelStatusQuery;
use crate::read_model::ports::ReadModelIndex;
use crate::shared::ports::PortError;

/// Returns SQLite read-model metadata.
pub struct GetReadModelStatusHandler<'a> {
    index: &'a dyn ReadModelIndex,
}

impl<'a> GetReadModelStatusHandler<'a> {
    /// Creates the handler.
    #[must_use]
    pub const fn new(index: &'a dyn ReadModelIndex) -> Self {
        Self { index }
    }

    /// Loads status from the index adapter.
    pub async fn handle(
        &self,
        _query: GetReadModelStatusQuery,
    ) -> Result<GetReadModelStatusOutput, PortError> {
        let status = self.index.status().await?;
        Ok(GetReadModelStatusOutput { status })
    }
}
