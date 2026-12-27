//! [`GitLab`].

use std::collections::BTreeSet;
use std::sync::Arc;

use application::merge_request::ports::{
    HostAccess, MergeRequestCounts, MergeRequestHost, MergeRequestPage,
};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{
    HostPerson, MergeRequest, MergeRequestCode, MergeRequestSearch, MergeRequestState,
    MergeRequestSummary, MergeRequestView, NewMergeRequest,
};
use serde::de::DeserializeOwned;
use serde_json::json;

use super::call::encoded;
use super::gitlab_api::GitLabApi;
use super::glab::Glab;
use super::graphql_rows::{Count, List, ListData, OneData};
use super::job_text::end_of_log;
use super::queries;
use super::rest_rows::{Changes, Commit, Diff, Discussion, Numbered, User, Written};

/// The most that a page of the REST API has.
const PAGE: usize = 100;
/// A merge request with more than this is read on the site.
const PAGES: usize = 10;
const NOT_FOUND: &str = "merge_request.not_found";
const PROJECT_NOT_FOUND: &str = "merge_request.project_not_found";

/// Merge requests of GitLab.
pub struct GitLab {
    api: GitLabApi,
}

impl GitLab {
    /// Uses `glab` for who entered through it, and the API for who gave a key.
    pub fn new(glab: Arc<Glab>) -> Result<Self, PortError> {
        Ok(Self { api: GitLabApi::new(glab)? })
    }

    /// Everything of a list that comes in pages, and whether something stayed out.
    async fn all<T: DeserializeOwned>(
        &self,
        access: &HostAccess,
        page: &str,
    ) -> Result<(Vec<T>, bool), PortError> {
        let mut all = Vec::new();
        for number in 1..=PAGES {
            let own = format!("{page}?per_page={PAGE}&page={number}");
            let read: Vec<T> = self.api.get(access, own).await?;
            let last = read.len() < PAGE;
            all.extend(read);
            if last {
                return Ok((all, false));
            }
        }
        Ok((all, true))
    }

    async fn diffs(&self, access: &HostAccess, own: &str) -> Result<(Vec<Diff>, bool), PortError> {
        match self.all(access, &format!("{own}/diffs")).await {
            Err(PortError::NotFound(_)) => {
                let read: Changes = self.api.get(access, format!("{own}/changes")).await?;
                Ok((read.changes, false))
            }
            other => other,
        }
    }

    /// Numbers of the ones that have a text in the title, or that bring a branch with that name.
    /// Queries only search by text in newer servers.
    async fn numbers(
        &self,
        access: &HostAccess,
        search: &MergeRequestSearch,
    ) -> Result<Option<Vec<String>>, PortError> {
        if search.text.trim().is_empty() {
            return Ok(None);
        }
        if let Some(number) = search.number() {
            return Ok(Some(vec![number.to_string()]));
        }
        let state = if search.view == MergeRequestView::Merged { "merged" } else { "opened" };
        let list = format!("{}?state={state}&per_page=50", requests(access));
        let title = format!("{list}&in=title&search={}", encoded(search.text.trim()));
        let mut found: Vec<Numbered> = self.api.get(access, title).await?;
        if let Some(branch) = search.branch() {
            let branch = format!("{list}&source_branch={}", encoded(branch));
            found.extend(self.api.get::<Vec<Numbered>>(access, branch).await?);
        }
        let numbers: BTreeSet<_> = found.into_iter().map(|own| own.iid.to_string()).collect();
        Ok(Some(numbers.into_iter().collect()))
    }
}

/// Page of the REST API with the merge requests of a project.
fn requests(access: &HostAccess) -> String {
    format!("projects/{}/merge_requests", encoded(&access.project.path))
}

fn no_project(access: &HostAccess) -> PortError {
    PortError::Refused { code: PROJECT_NOT_FOUND, subject: access.project.path.clone() }
}

#[async_trait]
impl MergeRequestHost for GitLab {
    async fn person(&self, access: &HostAccess) -> Result<HostPerson, PortError> {
        Ok(self.api.get::<User>(access, "user".to_owned()).await?.into())
    }

    async fn search(
        &self,
        access: &HostAccess,
        search: &MergeRequestSearch,
    ) -> Result<MergeRequestPage, PortError> {
        let numbers = self.numbers(access, search).await?;
        // An empty list of numbers would mean all of them to some servers.
        let nothing = numbers.as_ref().is_some_and(Vec::is_empty);
        let path = &access.project.path;
        let mut variables = json!({ "id": path, "path": path });
        if let Some(after) = &search.after {
            variables["after"] = json!(after);
        }
        if let Some(numbers) = numbers.filter(|own| !own.is_empty()) {
            variables["numbers"] = json!(numbers);
        }
        let read: ListData =
            self.api.query(access, |paid| queries::list(search.view, paid), variables).await?;
        let project = read.project.ok_or_else(|| no_project(access))?;
        let count = |own: Option<Count>| own.unwrap_or_default().count;
        let mut counts = MergeRequestCounts { open: count(project.open), ..Default::default() };
        let mut list = project.list;
        if let Some(person) = read.current_user {
            counts.mine = count(person.mine);
            counts.to_review = count(person.to_review);
            list = list.or(person.list);
        }
        let Some(list) = list.filter(|_| !nothing) else {
            return Ok(MergeRequestPage { counts, ..Default::default() });
        };
        let next = list.page_info.as_ref().filter(|own| own.has_next_page);
        let next = next.and_then(|own| own.end_cursor.clone());
        Ok(MergeRequestPage { merge_requests: list.summaries(), next, counts })
    }

    async fn of_branch(
        &self,
        access: &HostAccess,
        branch: &str,
    ) -> Result<Option<MergeRequestSummary>, PortError> {
        let variables = json!({ "id": access.project.path, "branches": [branch] });
        let read: ListData = self.api.query(access, queries::of_branch, variables).await?;
        let list = read.project.ok_or_else(|| no_project(access))?.list;
        let mut found: Vec<_> =
            list.into_iter().flat_map(List::summaries).filter(|own| own.brings(branch)).collect();
        let open = found.iter().position(|own| own.state == MergeRequestState::Open);
        Ok((!found.is_empty()).then(|| found.swap_remove(open.unwrap_or(0))))
    }

    async fn read(&self, access: &HostAccess, number: u64) -> Result<MergeRequest, PortError> {
        let variables = json!({ "id": access.project.path, "number": number.to_string() });
        let read: OneData = self.api.query(access, queries::one, variables).await?;
        let own = read.project.ok_or_else(|| no_project(access))?.merge_request;
        Ok(own.ok_or_else(|| PortError::missing(NOT_FOUND, ""))?.whole())
    }

    async fn code(&self, access: &HostAccess, number: u64) -> Result<MergeRequestCode, PortError> {
        let own = format!("{}/{number}", requests(access));
        let (diffs, commits, discussions) = tokio::try_join!(
            self.diffs(access, &own),
            self.api.get::<Vec<Commit>>(access, format!("{own}/commits?per_page={PAGE}")),
            async { self.all::<Discussion>(access, &format!("{own}/discussions")).await },
        )?;
        let mut code = MergeRequestCode {
            files: diffs.0.into_iter().map(Into::into).collect(),
            cut: diffs.1 || discussions.1 || commits.len() == PAGE,
            commits: commits.into_iter().map(Into::into).collect(),
            ..Default::default()
        };
        for discussion in discussions.0 {
            match discussion.sort() {
                Written::Thread(own) => code.threads.push(own),
                Written::Activity(own) => code.activity.extend(own),
            }
        }
        Ok(code)
    }

    async fn job_log(&self, access: &HostAccess, job: u64) -> Result<String, PortError> {
        let page = format!("projects/{}/jobs/{job}/trace", encoded(&access.project.path));
        Ok(end_of_log(&self.api.text(access, page).await?))
    }

    async fn open(&self, access: &HostAccess, new: &NewMergeRequest) -> Result<u64, PortError> {
        let body = json!({
            "source_branch": new.source().as_str(),
            "target_branch": new.target().as_str(),
            "title": new.title(),
            "description": new.description(),
        });
        Ok(self.api.post::<Numbered>(access, requests(access), body).await?.iid)
    }
}
