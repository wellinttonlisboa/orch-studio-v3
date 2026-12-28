//! [`KnowledgeIndex`].

use std::collections::HashMap;

use async_trait::async_trait;
use domain::{
    KnowledgeHit, KnowledgePiece, KnowledgeSource, ProjectId, SearchWords, Spread, SubjectReader,
};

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

/// A part whose subject nobody read yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadPiece {
    /// Tells its words from others. The same words are only read once.
    pub mark: String,
    /// Title and text.
    pub text: String,
}

/// The parts that are nearest to a text, and how near all of them are.
#[derive(Debug, Clone, PartialEq)]
pub struct NearPieces {
    /// The nearest first.
    pub nearest: Vec<(KnowledgePiece, f32)>,
    /// All of them.
    pub among: Spread,
}

/// Finds what is known about a project by its words. It only has copies, and can be made again.
#[async_trait]
pub trait KnowledgeIndex: Send + Sync {
    /// The version of everything that it has of a project.
    async fn stamps(
        &self,
        project_id: &ProjectId,
    ) -> Result<HashMap<KnowledgeKey, String>, PortError>;

    /// Documents that came in and have nothing to be found.
    async fn empty_documents(&self, project_id: &ProjectId) -> Result<Vec<String>, PortError>;

    /// Takes new versions in and lets go of what is gone, all or nothing.
    async fn change(
        &self,
        project_id: &ProjectId,
        gone: Vec<KnowledgeKey>,
        new: Vec<IndexedKnowledge>,
    ) -> Result<(), PortError>;

    /// The parts with any of the words, the best first. With `others`, the words that a CLI told
    /// about a part count as if they were in it.
    async fn search(
        &self,
        project_id: &ProjectId,
        words: &SearchWords,
        others: bool,
        most: usize,
    ) -> Result<Vec<KnowledgeHit>, PortError>;

    /// Parts of a project whose subject `reader` did not read yet.
    async fn unread(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
        most: usize,
    ) -> Result<Vec<UnreadPiece>, PortError>;

    /// Keeps what `reader` told about some parts, by their marks.
    async fn keep_subjects(
        &self,
        reader: SubjectReader,
        subjects: Vec<(String, Vec<f32>)>,
    ) -> Result<(), PortError>;

    /// Keeps the other words that a CLI told about some parts, by their marks.
    async fn keep_words(&self, words: Vec<(String, String)>) -> Result<(), PortError>;

    /// How many parts of a project have their subject read, and how many there are.
    async fn progress(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
    ) -> Result<(u32, u32), PortError>;

    /// The parts that are nearest to a text that `reader` read.
    async fn near(
        &self,
        project_id: &ProjectId,
        reader: SubjectReader,
        subject: Vec<f32>,
        most: usize,
    ) -> Result<NearPieces, PortError>;
}
