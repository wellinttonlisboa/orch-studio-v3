//! [`RedmineTracker`].

use application::issue::ports::{IssuePage, IssueTracker, TrackerAccess, TrackerAccount};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{Issue, IssueFilters, IssuePerson, IssueSearch, IssueStateChoice};

use super::redmine_api::RedmineApi;
use super::redmine_rows::{
    IssuePage as OneIssue, IssuesPage, MembersPage, Project, ProjectPage, ProjectsPage, Row,
    StatusesPage, UserPage, VersionsPage,
};

/// The most that the API gives at once.
const MOST: u64 = 100;
/// Beyond this, a person would not find a project in a list.
const PROJECT_PAGES: u64 = 20;
const PAGE_SIZE: u32 = 50;

/// Reads Redmine through its REST API, which an administrator turns on.
pub struct RedmineTracker {
    api: RedmineApi,
}

impl RedmineTracker {
    /// Creates the adapter.
    pub fn new() -> Result<Self, PortError> {
        Ok(Self { api: RedmineApi::new()? })
    }
}

fn number_search(number: u64) -> Vec<(&'static str, String)> {
    vec![("issue_id", number.to_string()), ("status_id", "*".to_owned())]
}

fn narrowed(search: &IssueSearch) -> Vec<(&'static str, String)> {
    let state = match search.state {
        IssueStateChoice::Open => "open".to_owned(),
        IssueStateChoice::Closed => "closed".to_owned(),
        IssueStateChoice::Any => "*".to_owned(),
        IssueStateChoice::One(id) => id.to_string(),
    };
    let person = search.person.map(|own| match own {
        IssuePerson::Me => "me".to_owned(),
        IssuePerson::Nobody => "!*".to_owned(),
        IssuePerson::One(id) => id.to_string(),
    });
    // The bar separates values there.
    let text = search.text.replace('|', " ").trim().to_owned();
    let text = (!text.is_empty()).then(|| format!("~{text}"));
    let mut query = vec![("status_id", state)];
    query.extend(person.map(|own| ("assigned_to_id", own)));
    query.extend(text.map(|own| ("subject", own)));
    query.extend(search.kind.map(|own| ("tracker_id", own.to_string())));
    query.extend(search.version.map(|own| ("fixed_version_id", own.to_string())));
    query
}

#[async_trait]
impl IssueTracker for RedmineTracker {
    async fn account(&self, access: &TrackerAccess) -> Result<TrackerAccount, PortError> {
        let UserPage { user } = self.api.read(access, "users/current.json", &[]).await?;
        let person = format!("{} {}", user.firstname, user.lastname).trim().to_owned();
        let mut projects = Vec::new();
        for page in 0..PROJECT_PAGES {
            let query = [("limit", MOST.to_string()), ("offset", (page * MOST).to_string())];
            let read: ProjectsPage = self.api.read(access, "projects.json", &query).await?;
            let last = read.projects.is_empty() || (page + 1) * MOST >= read.total_count;
            projects.extend(read.projects.into_iter().filter_map(Project::in_use));
            if last {
                break;
            }
        }
        projects.sort_by_key(|own| own.name.to_lowercase());
        Ok(TrackerAccount { person: if person.is_empty() { user.login } else { person }, projects })
    }

    async fn filters(
        &self,
        access: &TrackerAccess,
        project: u64,
    ) -> Result<IssueFilters, PortError> {
        let own = format!("projects/{project}.json");
        let trackers = [("include", "trackers".to_owned())];
        let versions = format!("projects/{project}/versions.json");
        let members = format!("projects/{project}/memberships.json");
        let most = [("limit", MOST.to_string())];
        let (own, states, versions, members) = tokio::join!(
            self.api.read::<ProjectPage>(access, &own, &trackers),
            self.api.read_if_allowed::<StatusesPage>(access, "issue_statuses.json", &[]),
            self.api.read_if_allowed::<VersionsPage>(access, &versions, &[]),
            self.api.read_if_allowed::<MembersPage>(access, &members, &most),
        );
        let versions = versions?.versions.into_iter().filter(|own| own.status != "closed");
        let mut people: Vec<_> = members?
            .memberships
            .into_iter()
            .filter_map(|own| own.user)
            .map(domain::IssueOption::from)
            .collect();
        people.sort_by_key(|own| own.name.to_lowercase());
        Ok(IssueFilters {
            kinds: own?.project.trackers.into_iter().map(Into::into).collect(),
            states: states?.issue_statuses.into_iter().map(Into::into).collect(),
            versions: versions.map(|own| own.named.into()).collect(),
            people,
        })
    }

    async fn search(
        &self,
        access: &TrackerAccess,
        project: u64,
        search: &IssueSearch,
    ) -> Result<IssuePage, PortError> {
        let mut query = search.number().map_or_else(|| narrowed(search), number_search);
        query.extend([
            ("project_id", project.to_string()),
            ("sort", "updated_on:desc".to_owned()),
            ("limit", PAGE_SIZE.to_string()),
            ("offset", (u64::from(search.page) * u64::from(PAGE_SIZE)).to_string()),
        ]);
        let page: IssuesPage = self.api.read(access, "issues.json", &query).await?;
        Ok(IssuePage {
            issues: page.issues.into_iter().map(Row::summary).collect(),
            total: page.total_count,
            page_size: PAGE_SIZE,
        })
    }

    async fn read(&self, access: &TrackerAccess, number: u64) -> Result<Issue, PortError> {
        let include = [("include", "journals,attachments".to_owned())];
        let page = format!("issues/{number}.json");
        Ok(self.api.read::<OneIssue>(access, &page, &include).await?.issue.whole())
    }
}
