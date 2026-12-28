//! [`SubjectReadingDto`].

use application::knowledge::ports::LocalModelState;
use application::knowledge::use_cases::GetSubjectReadingOutput;
use serde::{Deserialize, Serialize};
use specta::Type;

/// How the reading of subjects goes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct SubjectReadingDto {
    /// `nobody`, `cli`, `computer`, `openai`, or `voyage`.
    pub reader: String,
    /// Parts of the project that were read.
    pub read: u32,
    /// All the parts of the project.
    pub parts: u32,
    /// Code of what keeps it from going on.
    pub trouble: Option<String>,
    /// The model of this computer.
    pub model: LocalModelDto,
    /// The services that there is a key for.
    pub keys: Vec<String>,
}

/// The model of this computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Type)]
pub struct LocalModelDto {
    /// `missing`, `coming`, `ready`, or `failed`.
    pub state: String,
    /// Bytes that came, while it is coming.
    #[specta(type = f64)]
    pub done_bytes: u64,
    /// Bytes that it has.
    #[specta(type = f64)]
    pub bytes: u64,
    /// Code of why it did not come.
    pub failure: Option<String>,
}

impl From<GetSubjectReadingOutput> for SubjectReadingDto {
    fn from(value: GetSubjectReadingOutput) -> Self {
        let bytes = value.model_bytes;
        let (state, done_bytes, failure) = match value.model {
            LocalModelState::Missing => ("missing", 0, None),
            LocalModelState::Coming { done } => ("coming", done, None),
            LocalModelState::Ready => ("ready", bytes, None),
            LocalModelState::Failed(code) => ("failed", 0, Some(code.to_owned())),
        };
        Self {
            reader: value.reader.as_str().to_owned(),
            read: value.read,
            parts: value.parts,
            trouble: value.trouble,
            model: LocalModelDto { state: state.to_owned(), done_bytes, bytes, failure },
            keys: value.keys.into_iter().map(|own| own.as_str().to_owned()).collect(),
        }
    }
}
