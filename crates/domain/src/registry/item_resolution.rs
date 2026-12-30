//! [`ItemResolution`].

use super::commit_sha::CommitSha;
use super::item_origin::ItemOrigin;
use super::item_version::ItemVersion;

/// How an effective item was chosen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemResolution {
    /// Came from a lower layer and nothing above replaced it.
    Inherited,
    /// Replaced the same slug from a lower origin.
    Overrides {
        /// Origin that lost.
        origin: ItemOrigin,
        /// Version that lost.
        version: ItemVersion,
    },
    /// Held at a commit during sync.
    Pinned {
        /// Commit that is kept.
        commit: CommitSha,
    },
}

impl ItemResolution {
    /// Wire kind.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Inherited => "inherited",
            Self::Overrides { .. } => "overrides",
            Self::Pinned { .. } => "pinned",
        }
    }
}
