//! [`KnowledgeIndex`].

use std::collections::HashMap;

use async_trait::async_trait;
use domain::{KnowledgeHit, KnowledgeSource, ProjectId, SearchWords};

use crate::shared::ports::PortError;

/// What something is a part of, and which one.
pub type KnowledgeKey = (KnowledgeSource, String);

/// Something to be found, in the parts that it has now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedKnowledge {
    /// Which one.
    pub key: KnowledgeKey,
    /// Tells this version from the others.
    pub stamp: String,
    /// Title and text of each part.
    pub parts: Vec<(String, String)>,
}

/// Finds what is known about a project by its words. It only has copies, and can be made again.
#[async_trait]
pub trait KnowledgeIndex: Send + Sync {
    /// The version of everything that it has of a project.
    async fn stamps(
        &self,
        project_id: &ProjectId,
    ) -> Result<HashMap<KnowledgeKey, String>, PortError>;

    /// Takes new versions in and lets go of what is gone, all or nothing.
    async fn change(
        &self,
        project_id: &ProjectId,
        gone: Vec<KnowledgeKey>,
        new: Vec<IndexedKnowledge>,
    ) -> Result<(), PortError>;

    /// The parts with any of the words, the best first.
    async fn search(
        &self,
        project_id: &ProjectId,
        words: &SearchWords,
        most: usize,
    ) -> Result<Vec<KnowledgeHit>, PortError>;
}
