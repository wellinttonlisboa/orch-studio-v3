//! [`SharedCardIssueRepository`].

use std::collections::BTreeMap;

use application::issue::ports::CardIssueRepository;
use application::shared::ports::PortError;
use domain::{CardId, CardIssue, IssueComment, IssueText, ProjectId, TrackerAddress};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::project::ProjectFiles;
use crate::shared::database::{Database, Records};

const FILE: &str = "card-issues.json";

/// `.code/card-issues.json` tells the team which issue each card came from. The words of the issue
/// stay in the database of the computer: comments may have what must not go to a repository.
pub struct SharedCardIssueRepository {
    files: ProjectFiles,
    words: Records<StoredWords>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct CardIssuesFile {
    #[serde(default)]
    cards: BTreeMap<String, StoredLink>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredLink {
    address: String,
    number: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct StoredWords {
    used: Option<StoredText>,
    left_out: Option<StoredText>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredText {
    title: String,
    description: String,
    comments: Vec<StoredComment>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredComment {
    id: u64,
    author: String,
    text: String,
    at: i64,
}

impl From<&IssueText> for StoredText {
    fn from(own: &IssueText) -> Self {
        let comments = own.comments.iter().map(|own| StoredComment {
            id: own.id,
            author: own.author.clone(),
            text: own.text.clone(),
            at: own.written_at_unix_ms,
        });
        Self {
            title: own.title.clone(),
            description: own.description.clone(),
            comments: comments.collect(),
        }
    }
}

impl From<StoredText> for IssueText {
    fn from(own: StoredText) -> Self {
        let comments = own.comments.into_iter().map(|own| IssueComment {
            id: own.id,
            author: own.author,
            text: own.text,
            written_at_unix_ms: own.at,
        });
        Self { title: own.title, description: own.description, comments: comments.collect() }
    }
}

impl SharedCardIssueRepository {
    /// Uses the files of the projects and the database of the app.
    #[must_use]
    pub const fn new(files: ProjectFiles, database: Database) -> Self {
        Self { files, words: Records::new(database, "card_issue") }
    }
}

/// None for a link that somebody wrote in a way that cannot be used.
fn link(card: &str, own: &StoredLink) -> Option<(CardId, CardIssue)> {
    let (Ok(id), Ok(address)) = (CardId::new(card), TrackerAddress::new(&own.address)) else {
        warn!(card, "skip an unreadable issue of a card");
        return None;
    };
    Some((id, CardIssue { address, number: own.number, used: None, left_out: None }))
}

#[async_trait::async_trait]
impl CardIssueRepository for SharedCardIssueRepository {
    async fn list(&self, project_id: &ProjectId) -> Result<Vec<(CardId, CardIssue)>, PortError> {
        let file: CardIssuesFile = self.files.read(project_id, FILE).await?;
        Ok(file.cards.iter().filter_map(|(card, own)| link(card, own)).collect())
    }

    async fn find(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
    ) -> Result<Option<CardIssue>, PortError> {
        let file: CardIssuesFile = self.files.read(project_id, FILE).await?;
        let own = file.cards.get(card_id.as_str()).and_then(|own| link(card_id.as_str(), own));
        let Some((_, mut issue)) = own else { return Ok(None) };
        let words = self.words.find(project_id.as_str(), card_id.as_str()).await?;
        let words = words.unwrap_or_default();
        issue.used = words.used.map(Into::into);
        issue.left_out = words.left_out.map(Into::into);
        Ok(Some(issue))
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        card_id: &CardId,
        issue: &CardIssue,
    ) -> Result<(), PortError> {
        let own = StoredLink { address: issue.address.as_str().to_owned(), number: issue.number };
        let known = self.list(project_id).await?;
        let same = |(id, old): &(CardId, CardIssue)| {
            id == card_id && old.address == issue.address && old.number == issue.number
        };
        // A decision about the words does not change what the team has.
        if !known.iter().any(same) {
            let change = |file: &mut CardIssuesFile| {
                file.cards.insert(card_id.as_str().to_owned(), own);
                Ok(())
            };
            self.files.change(project_id, FILE, change).await?;
        }
        let words = StoredWords {
            used: issue.used.as_ref().map(Into::into),
            left_out: issue.left_out.as_ref().map(Into::into),
        };
        self.words.save(project_id.as_str(), card_id.as_str(), &words).await
    }

    async fn forget(&self, project_id: &ProjectId, card_id: &CardId) -> Result<(), PortError> {
        let file: CardIssuesFile = self.files.read(project_id, FILE).await?;
        if file.cards.contains_key(card_id.as_str()) {
            let change = |file: &mut CardIssuesFile| {
                file.cards.remove(card_id.as_str());
                Ok(())
            };
            self.files.change(project_id, FILE, change).await?;
        }
        self.words.delete(project_id.as_str(), card_id.as_str()).await.map(|_| ())
    }
}
