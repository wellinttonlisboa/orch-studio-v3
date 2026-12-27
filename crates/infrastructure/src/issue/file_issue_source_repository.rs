//! [`FileIssueSourceRepository`].

use std::collections::BTreeMap;

use application::issue::ports::IssueSourceRepository;
use application::shared::ports::PortError;
use domain::{CardType, IssueSource, ProjectId, TrackedProject, TrackerAddress};
use serde::{Deserialize, Serialize};

use crate::project::ProjectFiles;
use crate::shared::database::{Database, Records};

const FILE: &str = "issues.json";
const TRUSTED: &str = "trusted";

/// `.code/issues.json`, that the team shares. What this computer trusts stays in its database.
pub struct FileIssueSourceRepository {
    files: ProjectFiles,
    trusted: Records<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct IssuesFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    redmine: Option<StoredSource>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredSource {
    address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    project: Option<StoredProject>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    card_types: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredProject {
    id: u64,
    name: String,
}

impl StoredSource {
    fn new(source: &IssueSource) -> Self {
        let types = source.card_types.iter();
        Self {
            address: source.address.as_str().to_owned(),
            project: source
                .project
                .as_ref()
                .map(|own| StoredProject { id: own.id, name: own.name.clone() }),
            card_types: types.map(|(kind, own)| (kind.clone(), own.as_str().to_owned())).collect(),
        }
    }

    fn restore(self) -> Result<IssueSource, PortError> {
        let known =
            |(kind, token): (String, String)| Some((kind, CardType::from_str_token(&token)?));
        Ok(IssueSource {
            address: TrackerAddress::new(&self.address).map_err(PortError::rejected)?,
            project: self.project.map(|own| TrackedProject { id: own.id, name: own.name }),
            card_types: self.card_types.into_iter().filter_map(known).collect(),
        })
    }
}

impl FileIssueSourceRepository {
    /// Uses the files of the projects and the database of the app.
    #[must_use]
    pub const fn new(files: ProjectFiles, database: Database) -> Self {
        Self { files, trusted: Records::new(database, "issue_tracker") }
    }
}

#[async_trait::async_trait]
impl IssueSourceRepository for FileIssueSourceRepository {
    async fn load(&self, project_id: &ProjectId) -> Result<Option<IssueSource>, PortError> {
        let file: IssuesFile = self.files.read(project_id, FILE).await?;
        file.redmine.map(StoredSource::restore).transpose()
    }

    async fn save(
        &self,
        project_id: &ProjectId,
        source: Option<&IssueSource>,
    ) -> Result<(), PortError> {
        let own = source.map(StoredSource::new);
        let change = |file: &mut IssuesFile| {
            file.redmine = own;
            Ok(())
        };
        self.files.change(project_id, FILE, change).await
    }

    async fn trusted_address(
        &self,
        project_id: &ProjectId,
    ) -> Result<Option<TrackerAddress>, PortError> {
        let kept = self.trusted.find(project_id.as_str(), TRUSTED).await?;
        kept.map(|own| TrackerAddress::new(&own)).transpose().map_err(PortError::rejected)
    }

    async fn trust_address(
        &self,
        project_id: &ProjectId,
        address: &TrackerAddress,
    ) -> Result<(), PortError> {
        self.trusted.save(project_id.as_str(), TRUSTED, &address.as_str().to_owned()).await
    }
}
