//! [`KnowledgeBase`].

use std::collections::{HashMap, HashSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use domain::{
    Adr, AdrStatus, Card, CardStage, KnowledgeHit, KnowledgePiece, KnowledgeSource, Memory,
    Project, ProjectId, SearchWords, SubjectReader, holds_credential, split_document,
};

use super::SubjectReading;
use crate::board::ports::BoardRepository;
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
    /// Cards that were delivered.
    pub boards: &'a dyn BoardRepository,
    /// Finds them.
    pub index: &'a dyn KnowledgeIndex,
    /// Finds the same subject in other words.
    pub subjects: SubjectReading<'a>,
    /// Projects with documents that take long to read.
    pub waiting: &'a WaitingDocuments,
}

/// Projects with documents that nobody read yet, because it takes long. Someone reads them while
/// the app is open.
#[derive(Debug, Default)]
pub struct WaitingDocuments(Mutex<HashSet<ProjectId>>);

impl WaitingDocuments {
    /// The projects.
    #[must_use]
    pub fn projects(&self) -> Vec<ProjectId> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect()
    }

    /// Lets go of a project until something looks at it again.
    pub fn forget(&self, project_id: &ProjectId) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(project_id);
    }

    fn tell(&self, project_id: &ProjectId, waits: bool) {
        if waits {
            let mut own = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            own.insert(project_id.clone());
        } else {
            self.forget(project_id);
        }
    }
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

/// Without what has a password: it would go to a conversation, or to a service, without anyone
/// opening the file.
fn open(mut parts: Vec<(String, String)>) -> Vec<(String, String)> {
    parts.retain(|(title, text)| !holds_credential(title) && !holds_credential(text));
    parts
}

const MOST_OF_CARD: usize = 2;
/// The others say how the work was divided, and nothing about the project.
const DOCUMENTS_OF_CARD: [&str; 2] = ["spec.md", "plan.md"];
/// A person waits for the answer. Without it, the words are enough.
const PATIENCE: Duration = Duration::from_secs(4);
/// The subject of a long request is in its beginning.
const MOST_SEARCHED: usize = 2_000;
/// The first ones of a list are not much better than the next ones.
const SAME_RANK: f64 = 20.0;

/// One list out of two, by the place that each piece has in both.
fn together(
    by_words: Vec<KnowledgeHit>,
    near: Vec<KnowledgePiece>,
    most: usize,
) -> Vec<KnowledgeHit> {
    if near.is_empty() {
        return by_words;
    }
    let points =
        |place: usize| 1.0 / (SAME_RANK + f64::from(u32::try_from(place).unwrap_or(u32::MAX)));
    let ranked = by_words.into_iter().enumerate();
    let mut all: Vec<(f64, KnowledgeHit)> =
        ranked.map(|(place, hit)| (points(place), hit)).collect();
    for (place, piece) in near.into_iter().enumerate() {
        if let Some((sum, hit)) = all.iter_mut().find(|(_, hit)| hit.piece == piece) {
            *sum += points(place);
            hit.same_subject = true;
        } else {
            let hit = KnowledgeHit { piece, matched: 0, relevance: 0.0, same_subject: true };
            all.push((points(place), hit));
        }
    }
    all.sort_by(|(one, _), (two, _)| two.total_cmp(one));
    all.into_iter().take(most).map(|(_, hit)| hit).collect()
}

/// The title of a card is in all of its parts, and would fill the list with one card.
fn few_of_each_card(mut hits: Vec<KnowledgeHit>) -> Vec<KnowledgeHit> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    hits.retain(|hit| {
        if hit.piece.source != KnowledgeSource::Card {
            return true;
        }
        let count = seen.entry(hit.piece.place.clone()).or_default();
        *count += 1;
        *count <= MOST_OF_CARD
    });
    hits
}

/// One that was replaced or refused would lead who reads it the wrong way.
const fn is_in_force(adr: &Adr) -> bool {
    matches!(adr.status(), AdrStatus::Proposed | AdrStatus::Accepted)
}

impl KnowledgeBase<'_> {
    /// Finds what has any of the words or is about the same subject, as everything is now.
    pub(crate) async fn search(
        &self,
        project: &Project,
        text: &str,
        (most, deviations): (usize, f32),
    ) -> Result<Found, PortError> {
        let words = SearchWords::of(text);
        if words.as_slice().is_empty() {
            return Ok(Found { hits: Vec::new(), memories: Vec::new() });
        }
        let memories = self.refresh(project).await?;
        let reader = self.subjects.reader(Some(project.id())).await?;
        let others = reader == SubjectReader::Cli;
        let by_words = self.index.search(project.id(), &words, others, most).await?;
        let near = self.near(project, reader, text, (most, deviations)).await?;
        Ok(Found { hits: few_of_each_card(together(by_words, near, most)), memories })
    }

    async fn near(
        &self,
        project: &Project,
        reader: SubjectReader,
        text: &str,
        (most, deviations): (usize, f32),
    ) -> Result<Vec<KnowledgePiece>, PortError> {
        // A password that a person wrote does not go to a service.
        if reader.key_name().is_some() && holds_credential(text) {
            return Ok(Vec::new());
        }
        let text: String = text.chars().take(MOST_SEARCHED).collect();
        let subject = tokio::time::timeout(PATIENCE, self.subjects.subject_of(reader, &text));
        let Ok(Some(subject)) = subject.await else { return Ok(Vec::new()) };
        let found = self.index.near(project.id(), reader, subject, most).await?;
        let same =
            |(_, near): &(KnowledgePiece, f32)| reader.is_same(*near, found.among, deviations);
        Ok(found.nearest.iter().filter(|own| same(own)).map(|(piece, _)| piece.clone()).collect())
    }

    /// What was asked for in a card, and how it was planned. Each part says of which card it is.
    async fn parts_of(&self, project: &Project, card: &Card) -> Vec<(String, String)> {
        let mut parts = vec![(card.title().to_owned(), card.description().to_owned())];
        for name in DOCUMENTS_OF_CARD {
            let path = format!("{}/{name}", card.spec_dir());
            let text = self.documents.read(project.path(), &path).await.unwrap_or_default();
            parts.extend(split_document(&text).into_iter().map(|(heading, text)| {
                let heading = [card.title(), &heading].map(str::trim);
                let heading = heading.into_iter().filter(|own| !own.is_empty());
                (heading.collect::<Vec<_>>().join(" › "), text)
            }));
        }
        parts
    }

    /// Takes in what changed, also up to `most` documents that take long. Says if others wait.
    pub async fn take_in(&self, project: &Project, most: usize) -> Result<bool, PortError> {
        self.refresh_with(project, most).await.map(|(_, waits)| waits)
    }

    /// Takes in what changed since the last time. Nobody has to ask for it: people and agents
    /// change files at any moment. The documents that take long wait for [`Self::take_in`].
    pub(crate) async fn refresh(&self, project: &Project) -> Result<Vec<Memory>, PortError> {
        self.refresh_with(project, 0).await.map(|(memories, _)| memories)
    }

    async fn refresh_with(
        &self,
        project: &Project,
        mut most: usize,
    ) -> Result<(Vec<Memory>, bool), PortError> {
        let mut waits = false;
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
                new.push(IndexedKnowledge { key: key.clone(), stamp, parts: open(parts) });
            }
            there.insert(key);
        }
        if let Some(sources) = self.sources.load(project.id()).await? {
            for own in self.documents.list(project.path(), &sources).await? {
                let key = (KnowledgeSource::Document, own.path);
                if is_new(&key, &own.stamp) && own.takes_long && most == 0 {
                    waits = true;
                } else if is_new(&key, &own.stamp) {
                    most -= usize::from(own.takes_long);
                    // One that cannot be read is not tried again until it changes.
                    let text = self.documents.read(project.path(), &key.1).await;
                    let parts = open(split_document(&text.unwrap_or_default()));
                    new.push(IndexedKnowledge { key: key.clone(), stamp: own.stamp, parts });
                }
                there.insert(key);
            }
        }
        let board = self.boards.load(project.id()).await?;
        for own in board.cards().iter().filter(|own| own.stage() == CardStage::Done) {
            let key = (KnowledgeSource::Card, own.id().as_str().to_owned());
            let parts = self.parts_of(project, own).await;
            let stamp = stamp_of(&parts);
            if is_new(&key, &stamp) {
                new.push(IndexedKnowledge { key: key.clone(), stamp, parts: open(parts) });
            }
            there.insert(key);
        }
        let gone: Vec<_> = known.into_keys().filter(|key| !there.contains(key)).collect();
        if !gone.is_empty() || !new.is_empty() {
            self.index.change(project.id(), gone, new).await?;
        }
        self.waiting.tell(project.id(), waits);
        Ok((memories, waits))
    }
}
