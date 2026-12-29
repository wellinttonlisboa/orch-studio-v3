//! How a copy and its project come together.

use application::agent_session::use_cases::GetCopyMergeOutput;
use domain::{
    ConflictedFile, FileConflict, MergeAnswer, MergeChoice, MergeSide, MergeWork, TextPiece,
};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::agent_run::FileChangeDto;

/// Lines around a conflict that tell where it is.
const LINES_AROUND: usize = 2;

/// Lines that both sides changed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MergeConflictDto {
    /// Another one when a side changes.
    pub id: String,
    /// The first of its lines in the project.
    pub line: usize,
    /// Settled lines right above.
    pub above: String,
    /// How they were when the copy was made.
    pub before: String,
    /// How they are in the project.
    pub project: String,
    /// How they are in the copy.
    pub conversation: String,
    /// Settled lines right below.
    pub below: String,
}

/// A file where one of the sides stays whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct WholeConflictDto {
    /// Another one when a side changes.
    pub id: String,
    /// Bytes in the project. None when it was deleted there.
    pub project_bytes: Option<u64>,
    /// Bytes in the copy. None when it was deleted there.
    pub conversation_bytes: Option<u64>,
}

/// A file that does not come together by itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ConflictedFileDto {
    /// Its path from the root of the repository.
    pub path: String,
    /// Places to decide. Empty when one of the sides stays whole.
    pub lines: Vec<MergeConflictDto>,
    /// Set when one of the sides stays whole.
    pub whole: Option<WholeConflictDto>,
}

/// How a conflict ends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MergeAnswerDto {
    /// As the project has it.
    Project,
    /// As the copy has it.
    Conversation,
    /// First the lines of the project, then the ones of the copy.
    Both,
    /// With other lines.
    Text {
        /// The lines.
        text: String,
    },
    /// As the agent proposed.
    Proposed,
}

/// What a person decides about a conflict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MergeChoiceDto {
    /// Id of the conflict.
    pub id: String,
    /// None when it is open again.
    pub answer: Option<MergeAnswerDto>,
}

/// What the agent proposed for a conflict.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MergeProposalDto {
    /// Id of the conflict.
    pub id: String,
    /// Its answer.
    pub answer: MergeAnswerDto,
    /// Its reason.
    pub why: String,
}

/// What was decided and proposed until now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct MergeWorkDto {
    /// What the agent was asked about.
    pub asked: Vec<String>,
    /// What it answered.
    pub proposals: Vec<MergeProposalDto>,
    /// What the person decided.
    pub choices: Vec<MergeChoiceDto>,
}

/// What comes to the project by itself, what does not, and what was decided about it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct CopyMergeDto {
    /// Files that need nobody.
    pub alone: Vec<FileChangeDto>,
    /// Files that both sides changed.
    pub conflicts: Vec<ConflictedFileDto>,
    /// What was decided until now.
    pub work: MergeWorkDto,
}

/// What a person decides about some conflicts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct ChooseMergeBody {
    /// One for each conflict.
    pub choices: Vec<MergeChoiceDto>,
}

/// What to ask the agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct AskMergeBody {
    /// Ids of the conflicts. Empty for every one that is open.
    pub conflicts: Vec<String>,
}

impl From<&MergeAnswer> for MergeAnswerDto {
    fn from(value: &MergeAnswer) -> Self {
        match value {
            MergeAnswer::Side(MergeSide::Project) => Self::Project,
            MergeAnswer::Side(MergeSide::Conversation) => Self::Conversation,
            MergeAnswer::Both => Self::Both,
            MergeAnswer::Text(text) => Self::Text { text: text.clone() },
        }
    }
}

impl From<MergeAnswerDto> for MergeChoice {
    fn from(value: MergeAnswerDto) -> Self {
        Self::Own(match value {
            MergeAnswerDto::Project => MergeAnswer::Side(MergeSide::Project),
            MergeAnswerDto::Conversation => MergeAnswer::Side(MergeSide::Conversation),
            MergeAnswerDto::Both => MergeAnswer::Both,
            MergeAnswerDto::Text { text } => MergeAnswer::Text(text),
            MergeAnswerDto::Proposed => return Self::Proposed,
        })
    }
}

impl From<MergeWork> for MergeWorkDto {
    fn from(value: MergeWork) -> Self {
        let proposals = value.proposals.into_iter().map(|(id, own)| MergeProposalDto {
            id,
            answer: (&own.answer).into(),
            why: own.why,
        });
        let choices = value.choices.into_iter().map(|(id, own)| {
            let answer = match own {
                MergeChoice::Own(answer) => (&answer).into(),
                MergeChoice::Proposed => MergeAnswerDto::Proposed,
            };
            MergeChoiceDto { id, answer: Some(answer) }
        });
        Self { asked: value.asked, proposals: proposals.collect(), choices: choices.collect() }
    }
}

fn lines_of(pieces: &[TextPiece]) -> Vec<MergeConflictDto> {
    let settled = |at: Option<usize>| match at.and_then(|own| pieces.get(own)) {
        Some(TextPiece::Settled(text)) => text.split_inclusive('\n').collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    let conflicts = pieces.iter().enumerate().filter_map(|(at, own)| {
        let TextPiece::Conflict(own) = own else { return None };
        let above = settled(at.checked_sub(1));
        Some(MergeConflictDto {
            id: own.id.clone(),
            line: own.line,
            above: above[above.len().saturating_sub(LINES_AROUND)..].concat(),
            before: own.before.clone(),
            project: own.project.clone(),
            conversation: own.conversation.clone(),
            below: settled(Some(at + 1)).into_iter().take(LINES_AROUND).collect(),
        })
    });
    conflicts.collect()
}

impl From<ConflictedFile> for ConflictedFileDto {
    fn from(value: ConflictedFile) -> Self {
        let (lines, whole) = match value.conflict {
            FileConflict::Lines(pieces) => (lines_of(&pieces), None),
            FileConflict::Whole { id, project, conversation } => {
                let (project_bytes, conversation_bytes) = (project, conversation);
                (Vec::new(), Some(WholeConflictDto { id, project_bytes, conversation_bytes }))
            }
        };
        Self { path: value.path, lines, whole }
    }
}

impl From<GetCopyMergeOutput> for CopyMergeDto {
    fn from(value: GetCopyMergeOutput) -> Self {
        Self {
            alone: value.merge.alone.into_iter().map(Into::into).collect(),
            conflicts: value.merge.conflicts.into_iter().map(Into::into).collect(),
            work: value.work.into(),
        }
    }
}
