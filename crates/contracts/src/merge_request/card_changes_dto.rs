use application::merge_request::use_cases::{AskedCommit, CardChanges};
use domain::OutgoingFile;
use serde::{Deserialize, Serialize};
use specta::Type;

/// A file with changes that are in no commit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OutgoingFileDto {
    /// Its path, from the top of the repository.
    pub path: String,
    /// `added`, `modified`, or `deleted`.
    pub kind: String,
    /// Lines added.
    pub added: u32,
    /// Lines removed.
    pub removed: u32,
    /// Whether the name says that a credential may be inside.
    pub may_have_secret: bool,
}

/// What a card has that the server does not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct CardChangesDto {
    /// Branch of the card.
    pub source_branch: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Commits that the other branch does not have. None when the branch does not exist yet.
    pub commits: Option<u32>,
    /// Commits that were never sent.
    pub commits_to_send: u32,
    /// Commits that the same branch has on the server and not here.
    pub commits_to_bring: u32,
    /// Files with changes that are in no commit.
    pub files: Vec<OutgoingFileDto>,
}

/// A commit that the person asked for.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct AskedCommitBody {
    /// Files that go in it.
    pub files: Vec<String>,
    /// Its message.
    pub message: String,
}

/// Makes a commit in the branch of a card, sends the branch, or both.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct SendCardChangesBody {
    /// The commit.
    pub commit: Option<AskedCommitBody>,
    /// Whether the branch goes to the server.
    pub send: bool,
}

/// Asks the agent to solve why a commit was refused.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct AskAgentAboutCommitBody {
    /// What the checks of the repository wrote.
    pub output: String,
}

/// Opens the merge request of a card.
#[derive(Debug, Clone, Deserialize, Type)]
pub struct OpenMergeRequestBody {
    /// Title.
    pub title: String,
    /// Description.
    pub description: String,
    /// Branch it goes to.
    pub target_branch: String,
    /// Whether it is not ready yet.
    pub draft: bool,
    /// Commit to make before, with what is in none.
    pub commit: Option<AskedCommitBody>,
}

/// One that was just opened.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Type)]
pub struct OpenedMergeRequestDto {
    /// Its number.
    pub number: u32,
}

impl From<OutgoingFile> for OutgoingFileDto {
    fn from(own: OutgoingFile) -> Self {
        Self {
            may_have_secret: own.may_have_secret(),
            kind: own.kind.as_str().to_owned(),
            path: own.path,
            added: own.added,
            removed: own.removed,
        }
    }
}

impl From<CardChanges> for CardChangesDto {
    fn from(own: CardChanges) -> Self {
        Self {
            source_branch: own.source.as_str().to_owned(),
            target_branch: own.target.as_str().to_owned(),
            commits: own.outgoing.map(|own| own.commits),
            commits_to_send: own.outgoing.map_or(0, |own| own.to_send),
            commits_to_bring: own.outgoing.map_or(0, |own| own.to_bring),
            files: own.files.into_iter().map(Into::into).collect(),
        }
    }
}

impl From<AskedCommitBody> for AskedCommit {
    fn from(own: AskedCommitBody) -> Self {
        Self { files: own.files, message: own.message }
    }
}
