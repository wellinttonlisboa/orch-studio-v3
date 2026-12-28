//! [`SubjectModel`] and [`LocalModel`].

use async_trait::async_trait;
use domain::SubjectReader;

use crate::shared::ports::PortError;

/// What a text is read for. Models tell the two apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadFor {
    /// To be found later.
    Keeping,
    /// To find others.
    Searching,
}

/// Texts to turn into numbers.
pub struct SubjectTexts {
    /// Who does it.
    pub reader: SubjectReader,
    /// Key of the person, for a service.
    pub key: Option<String>,
    /// The texts.
    pub texts: Vec<String>,
    /// What for.
    pub read_for: ReadFor,
}

/// Turns texts into numbers. Two texts about the same subject get near ones.
#[async_trait]
pub trait SubjectModel: Send + Sync {
    /// One line of numbers for each text, with length 1.
    async fn read(&self, texts: SubjectTexts) -> Result<Vec<Vec<f32>>, PortError>;
}

/// Where the model of this computer is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalModelState {
    /// Not here.
    Missing,
    /// On the way.
    Coming {
        /// Bytes that are here.
        done: u64,
    },
    /// Ready to work.
    Ready,
    /// It did not come. The code says why.
    Failed(&'static str),
}

/// The model that works on this computer.
pub trait LocalModel: Send + Sync {
    /// Where it is now.
    fn state(&self) -> LocalModelState;

    /// How many bytes it has.
    fn bytes(&self) -> u64;

    /// Begins to bring it, and goes on from where it stopped. Nothing when it is here or coming.
    fn fetch(&self);

    /// Stops what is coming and deletes what is here.
    fn remove(&self) -> Result<(), PortError>;
}
