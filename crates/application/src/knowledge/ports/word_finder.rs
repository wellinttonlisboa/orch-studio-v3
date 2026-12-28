//! [`WordFinder`].

use async_trait::async_trait;
use domain::AgentKindSlug;

use crate::shared::ports::PortError;

/// Asks a CLI of the person for other words that say the same as a text.
#[async_trait]
pub trait WordFinder: Send + Sync {
    /// The words for each text, or nothing for one that has none.
    async fn other_words(
        &self,
        cli: &AgentKindSlug,
        texts: Vec<String>,
    ) -> Result<Vec<String>, PortError>;
}
