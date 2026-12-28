//! How the reading of subjects goes: [`GetSubjectReadingHandler`].

use domain::{ProjectId, SubjectReader};

use crate::knowledge::ports::LocalModelState;
use crate::knowledge::services::KnowledgeBase;
use crate::project::ports::ProjectRepository;
use crate::shared::ports::PortError;

/// How the reading of subjects goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetSubjectReadingOutput {
    /// Who does it.
    pub reader: SubjectReader,
    /// Parts of the project that were read.
    pub read: u32,
    /// All the parts of the project.
    pub parts: u32,
    /// Code of what keeps it from going on.
    pub trouble: Option<String>,
    /// Where the model of this computer is.
    pub model: LocalModelState,
    /// How many bytes that model has.
    pub model_bytes: u64,
    /// The services that there is a key for.
    pub keys: Vec<SubjectReader>,
}

/// Tells how the reading of subjects goes in a project or, without one, in general.
pub struct GetSubjectReadingHandler<'a> {
    /// Registered projects.
    pub projects: &'a dyn ProjectRepository,
    /// What is known.
    pub base: KnowledgeBase<'a>,
}

impl GetSubjectReadingHandler<'_> {
    /// Runs the use case.
    pub async fn handle(
        &self,
        project_id: Option<String>,
    ) -> Result<GetSubjectReadingOutput, PortError> {
        let subjects = self.base.subjects;
        let project_id = project_id.map(ProjectId::new).transpose().map_err(PortError::rejected)?;
        let reader = subjects.reader(project_id.as_ref()).await?;
        let (mut read, mut parts) = (0, 0);
        if let Some(id) = &project_id {
            let project = self.projects.find_by_id(id).await?;
            let project = project.ok_or_else(|| PortError::missing("project.not_found", ""))?;
            if reader != SubjectReader::Nobody {
                self.base.refresh(&project).await?;
                (read, parts) = subjects.index.progress(id, reader).await?;
            }
        }
        let mut keys = Vec::new();
        for own in [SubjectReader::OpenAi, SubjectReader::Voyage] {
            if subjects.has_key(own).await? {
                keys.push(own);
            }
        }
        Ok(GetSubjectReadingOutput {
            reader,
            read,
            parts,
            trouble: subjects.troubles.of(reader),
            model: subjects.local.state(),
            model_bytes: subjects.local.bytes(),
            keys,
        })
    }
}
