//! [`SubjectModels`].

use application::knowledge::ports::{SubjectModel, SubjectTexts};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::SubjectReader;

use super::{LocalSubjectModel, ServiceSubjectModel};

/// Hands the texts to who the person chose.
pub struct SubjectModels {
    /// On this computer.
    pub local: LocalSubjectModel,
    /// Everywhere else.
    pub services: ServiceSubjectModel,
}

#[async_trait]
impl SubjectModel for SubjectModels {
    async fn read(&self, texts: SubjectTexts) -> Result<Vec<Vec<f32>>, PortError> {
        match texts.reader {
            SubjectReader::Nobody | SubjectReader::Cli => Ok(Vec::new()),
            SubjectReader::Computer => self.local.read(texts.texts, texts.read_for).await,
            SubjectReader::OpenAi | SubjectReader::Voyage => self.services.read(texts).await,
        }
    }
}
