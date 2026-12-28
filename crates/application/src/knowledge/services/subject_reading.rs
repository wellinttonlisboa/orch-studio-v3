//! [`SubjectReading`] and [`SubjectTroubles`].

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use domain::{
    AgentKindSlug, MemoryChoices, ProjectId, SecretKey, SecretRef, SecretScope, SubjectReader,
    holds_credential,
};

use crate::knowledge::ports::{
    KnowledgeIndex, LocalModel, LocalModelState, MemoryChoicesRepository, ReadFor, SubjectModel,
    SubjectTexts, WordFinder,
};
use crate::shared::ports::PortError;
use crate::vault::ports::{SecretMetadataRepository, SecretStorePort};

const NO_CLI: &str = "knowledge.no_cli";
const CLI_REFUSED: &str = "knowledge.cli_refused";
/// A service takes them in one call, and the person sees the progress.
const AT_ONCE: usize = 16;
/// Someone who failed is not asked again before this, unless a person changes something.
const REST: Duration = Duration::from_mins(1);
/// An answer that is of no use costs the plan of the person all the same.
const REST_OF_CLI: Duration = Duration::from_mins(30);

/// Why each reader does not work now. Only while the app is open.
#[derive(Debug, Default)]
pub struct SubjectTroubles(Mutex<HashMap<SubjectReader, (Instant, String)>>);

impl SubjectTroubles {
    /// The code of the failure of a reader.
    #[must_use]
    pub fn of(&self, reader: SubjectReader) -> Option<String> {
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&reader).map(|(_, code)| code.clone())
    }

    fn rests(&self, reader: SubjectReader) -> bool {
        let rest = if reader == SubjectReader::Cli { REST_OF_CLI } else { REST };
        let all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.get(&reader).is_some_and(|(at, _)| at.elapsed() < rest)
    }

    fn tell(&self, reader: SubjectReader, error: &PortError) {
        let code = match error {
            PortError::Refused { code, .. } => (*code).to_owned(),
            // The others never leave the log.
            _ => "knowledge.reader_unreachable".to_owned(),
        };
        let mut all = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        all.insert(reader, (Instant::now(), code));
    }

    /// Lets everyone try again.
    pub fn clear(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }

    fn forget(&self, reader: SubjectReader) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).remove(&reader);
    }
}

/// Reads subjects with who the person chose for a project.
#[derive(Clone, Copy)]
pub struct SubjectReading<'a> {
    /// Who the person chose.
    pub choices: &'a dyn MemoryChoicesRepository,
    /// Turns texts into numbers.
    pub model: &'a dyn SubjectModel,
    /// Asks a CLI for other words.
    pub words: &'a dyn WordFinder,
    /// The one of this computer.
    pub local: &'a dyn LocalModel,
    /// Keeps the numbers.
    pub index: &'a dyn KnowledgeIndex,
    /// Which keys there are.
    pub metadata: &'a dyn SecretMetadataRepository,
    /// The keys.
    pub store: &'a dyn SecretStorePort,
    /// Who does not work now.
    pub troubles: &'a SubjectTroubles,
}

impl SubjectReading<'_> {
    /// Who reads the subjects of a project or, without one, in general.
    pub async fn reader(&self, project_id: Option<&ProjectId>) -> Result<SubjectReader, PortError> {
        Ok(self.chosen(project_id).await?.reads_subjects())
    }

    async fn chosen(&self, project_id: Option<&ProjectId>) -> Result<MemoryChoices, PortError> {
        let general = self.choices.load(None).await?;
        let Some(id) = project_id else { return Ok(general) };
        Ok(self.choices.load(Some(id)).await?.over(general))
    }

    /// Whether there is a key for a service. Does not open the vault.
    pub async fn has_key(&self, reader: SubjectReader) -> Result<bool, PortError> {
        let Some(place) = key_place(reader)? else { return Ok(false) };
        Ok(self.metadata.find(place.scope(), place.key()).await?.is_some())
    }

    async fn key(&self, reader: SubjectReader) -> Result<Option<String>, PortError> {
        let Some(place) = key_place(reader)? else { return Ok(None) };
        let missing = || PortError::Refused {
            code: "knowledge.missing_key",
            subject: reader.service().to_owned(),
        };
        if !self.has_key(reader).await? {
            return Err(missing());
        }
        let key = self.store.get(&place).await?.ok_or_else(missing)?;
        String::from_utf8(key).map(|own| Some(own.trim().to_owned())).map_err(|_| missing())
    }

    async fn ask(
        &self,
        reader: SubjectReader,
        texts: Vec<String>,
        read_for: ReadFor,
    ) -> Result<Vec<Vec<f32>>, PortError> {
        let count = texts.len();
        let key = self.key(reader).await?;
        let read = self.model.read(SubjectTexts { reader, key, texts, read_for }).await?;
        if read.len() != count {
            let subject = reader.service().to_owned();
            return Err(PortError::Refused { code: "knowledge.reader_refused", subject });
        }
        Ok(read)
    }

    async fn ask_cli(
        &self,
        cli: Option<AgentKindSlug>,
        texts: Vec<String>,
    ) -> Result<Vec<String>, PortError> {
        let refused = |code| PortError::Refused { code, subject: String::new() };
        let cli = cli.ok_or_else(|| refused(NO_CLI))?;
        let count = texts.len();
        let mut words = self.words.other_words(&cli, texts).await?;
        if words.len() != count {
            return Err(refused(CLI_REFUSED));
        }
        for own in words.iter_mut().filter(|own| holds_credential(own)) {
            own.clear();
        }
        Ok(words)
    }

    fn can_work(&self, reader: SubjectReader) -> bool {
        let is_here =
            reader != SubjectReader::Computer || self.local.state() == LocalModelState::Ready;
        reader != SubjectReader::Nobody && is_here && !self.troubles.rests(reader)
    }

    /// The subject of a text to search for. None when nobody can tell now.
    pub async fn subject_of(&self, reader: SubjectReader, text: &str) -> Option<Vec<f32>> {
        if !reader.compares() || !self.can_work(reader) {
            return None;
        }
        match self.ask(reader, vec![text.to_owned()], ReadFor::Searching).await {
            Ok(read) => read.into_iter().next(),
            Err(error) => {
                self.troubles.tell(reader, &error);
                None
            }
        }
    }

    /// Reads some more parts of a project. Says if there may be others.
    pub async fn go_on(&self, project_id: &ProjectId) -> Result<bool, PortError> {
        let chosen = self.chosen(Some(project_id)).await?;
        let reader = chosen.reads_subjects();
        if !self.can_work(reader) {
            return Ok(false);
        }
        let unread = self.index.unread(project_id, reader, AT_ONCE).await?;
        if unread.is_empty() {
            return Ok(false);
        }
        let texts = unread.iter().map(|own| own.text.clone()).collect();
        let marks = unread.into_iter().map(|own| own.mark);
        let done = if reader == SubjectReader::Cli {
            match self.ask_cli(chosen.subjects_cli, texts).await {
                Ok(words) => Ok(self.index.keep_words(marks.zip(words).collect()).await?),
                Err(error) => Err(error),
            }
        } else {
            match self.ask(reader, texts, ReadFor::Keeping).await {
                Ok(read) => Ok(self.index.keep_subjects(reader, marks.zip(read).collect()).await?),
                Err(error) => Err(error),
            }
        };
        match done {
            Ok(()) => {
                self.troubles.forget(reader);
                Ok(true)
            }
            Err(error) => {
                self.troubles.tell(reader, &error);
                Ok(false)
            }
        }
    }
}

fn key_place(reader: SubjectReader) -> Result<Option<SecretRef>, PortError> {
    let Some(name) = reader.key_name() else { return Ok(None) };
    let key = SecretKey::new(name).map_err(PortError::rejected)?;
    Ok(Some(SecretRef::new(SecretScope::Global, key)))
}
