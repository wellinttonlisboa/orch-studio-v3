//! [`KnowledgeBase`].

use std::collections::HashSet;
use std::hash::{DefaultHasher, Hash, Hasher};

use domain::{
    Adr, AdrStatus, KnowledgeHit, KnowledgeSource, Memory, Project, SearchWords, holds_credential,
    split_document,
};

use crate::knowledge::ports::{
    AdrRepository, DocumentSourceRepository, IndexedKnowledge, KnowledgeIndex, KnowledgeKey,
    MemoryRepository, ProjectDocuments,
};
use crate::shared::ports::PortError;

/// Everything that is known about a project, in one search.
#[derive(Clone, Copy)]
pub struct KnowledgeBase<'a> {
    /// Memories.
    pub memories: &'a dyn MemoryRepository,
    /// Decisions.
    pub decisions: &'a dyn AdrRepository,
    /// Which documents.
    pub sources: &'a dyn DocumentSourceRepository,
    /// The documents.
    pub documents: &'a dyn ProjectDocuments,
    /// Finds them.
    pub index: &'a dyn KnowledgeIndex,
}

/// What a search looked at.
pub struct Found {
    pub hits: Vec<KnowledgeHit>,
    pub memories: Vec<Memory>,
}

/// From what it says: Git and people change files without any date in them.
fn stamp_of(parts: &[(String, String)]) -> String {
    let mut hasher = DefaultHasher::new();
    parts.hash(&mut hasher);
    hasher.finish().to_string()
}

/// One that was replaced or refused would lead who reads it the wrong way.
const fn is_in_force(adr: &Adr) -> bool {
    matches!(adr.status(), AdrStatus::Proposed | AdrStatus::Accepted)
}

impl KnowledgeBase<'_> {
    /// Finds what has any of the words, as everything is now.
    pub(crate) async fn search(
        &self,
        project: &Project,
        words: &SearchWords,
        most: usize,
    ) -> Result<Found, PortError> {
        if words.as_slice().is_empty() {
            return Ok(Found { hits: Vec::new(), memories: Vec::new() });
        }
        let memories = self.refresh(project).await?;
        let hits = self.index.search(project.id(), words, most).await?;
        Ok(Found { hits, memories })
    }

    /// Takes in what changed since the last time. Nobody has to ask for it: people and agents
    /// change files at any moment.
    async fn refresh(&self, project: &Project) -> Result<Vec<Memory>, PortError> {
        let known = self.index.stamps(project.id()).await?;
        let is_new =
            |key: &KnowledgeKey, stamp: &str| known.get(key).is_none_or(|own| own != stamp);
        let mut there: HashSet<KnowledgeKey> = HashSet::new();
        let mut new = Vec::new();

        let memories = self.memories.list(project.id()).await?;
        for own in &memories {
            let key = (KnowledgeSource::Memory, own.id().as_str().to_owned());
            let parts = vec![(String::new(), own.text().to_owned())];
            let stamp = stamp_of(&parts);
            if is_new(&key, &stamp) {
                new.push(IndexedKnowledge { key: key.clone(), stamp, parts });
            }
            there.insert(key);
        }
        for own in self.decisions.list(project.id()).await?.iter().filter(|own| is_in_force(own)) {
            let key = (KnowledgeSource::Decision, own.id().as_str().to_owned());
            let text = [own.decision(), own.context(), own.consequences()];
            let text = text.into_iter().filter(|own| !own.trim().is_empty());
            let text = text.collect::<Vec<_>>().join("\n\n");
            let parts = vec![(own.title().to_owned(), text)];
            let stamp = stamp_of(&parts);
            if is_new(&key, &stamp) {
                new.push(IndexedKnowledge { key: key.clone(), stamp, parts });
            }
            there.insert(key);
        }
        if let Some(sources) = self.sources.load(project.id()).await? {
            for own in self.documents.list(project.path(), &sources).await? {
                let key = (KnowledgeSource::Document, own.path);
                if is_new(&key, &own.stamp)
                    && let Some(text) = self.documents.read(project.path(), &key.1).await
                {
                    let mut parts = split_document(&text);
                    // It would go to a conversation without anyone opening the file.
                    parts.retain(|(_, text)| !holds_credential(text));
                    new.push(IndexedKnowledge { key: key.clone(), stamp: own.stamp, parts });
                }
                there.insert(key);
            }
        }
        let gone: Vec<_> = known.into_keys().filter(|key| !there.contains(key)).collect();
        if !gone.is_empty() || !new.is_empty() {
            self.index.change(project.id(), gone, new).await?;
        }
        Ok(memories)
    }
}
