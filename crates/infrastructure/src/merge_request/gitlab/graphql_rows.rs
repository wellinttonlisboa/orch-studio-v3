//! What the queries answer.

use domain::{
    Approvals, FailedJob, HostPerson, MergeRequest, MergeRequestReviewer, MergeRequestState,
    MergeRequestSummary, Pipeline, PipelineState,
};
use serde::Deserialize;

use super::rest_rows::moment;

#[derive(Debug, Deserialize)]
pub(super) struct QueryAnswer<T> {
    #[serde(default = "Option::default")]
    pub(super) data: Option<T>,
    #[serde(default = "Vec::new")]
    pub(super) errors: Vec<QueryError>,
}

#[derive(Debug, Deserialize)]
pub(super) struct QueryError {
    #[serde(default)]
    pub(super) message: String,
}

impl<T> QueryAnswer<T> {
    /// Whether the server does not know a field that begins like this.
    pub(super) fn misses(&self, field: &str) -> bool {
        self.errors.iter().any(|own| {
            own.message.contains(&format!("'{field}")) && own.message.contains("doesn't exist")
        })
    }
}

#[derive(Debug, Deserialize)]
pub(super) struct Nodes<T> {
    #[serde(default = "Vec::new")]
    pub(super) nodes: Vec<Option<T>>,
}

impl<T> Nodes<T> {
    fn all(self) -> impl Iterator<Item = T> {
        self.nodes.into_iter().flatten()
    }
}

#[derive(Debug, Default, Deserialize)]
pub(super) struct Count {
    #[serde(default)]
    pub(super) count: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PageInfo {
    pub(super) has_next_page: bool,
    pub(super) end_cursor: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct List {
    pub(super) nodes: Vec<Option<Row>>,
    pub(super) page_info: Option<PageInfo>,
}

impl List {
    pub(super) fn summaries(self) -> Vec<MergeRequestSummary> {
        self.nodes.into_iter().flatten().map(Row::summary).collect()
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ListData {
    pub(super) current_user: Option<PersonLists>,
    pub(super) project: Option<ProjectLists>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct PersonLists {
    #[serde(default)]
    pub(super) mine: Option<Count>,
    #[serde(default)]
    pub(super) to_review: Option<Count>,
    pub(super) list: Option<List>,
}

#[derive(Debug, Deserialize)]
pub(super) struct ProjectLists {
    #[serde(default)]
    pub(super) open: Option<Count>,
    pub(super) list: Option<List>,
}

#[derive(Debug, Deserialize)]
pub(super) struct OneData {
    pub(super) project: Option<ProjectOne>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ProjectOne {
    pub(super) merge_request: Option<WholeRow>,
}

#[derive(Debug, Deserialize)]
struct Person {
    #[serde(default)]
    name: String,
    username: String,
}

impl From<Person> for HostPerson {
    fn from(own: Person) -> Self {
        Self { name: own.name, username: own.username }
    }
}

#[derive(Debug, Deserialize)]
struct Handle {
    #[allow(dead_code)]
    username: String,
}

#[derive(Debug, Deserialize)]
struct Job {
    id: Option<String>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PipelineRow {
    status: String,
    finished_at: Option<String>,
    jobs: Option<Nodes<Job>>,
}

impl PipelineRow {
    fn state(&self) -> PipelineState {
        match self.status.as_str() {
            "SUCCESS" => PipelineState::Passed,
            "FAILED" => PipelineState::Failed,
            "CANCELED" | "CANCELING" | "MANUAL" | "SKIPPED" => PipelineState::Stopped,
            _ => PipelineState::Running,
        }
    }

    fn whole(self) -> Pipeline {
        let state = self.state();
        let jobs = self.jobs.into_iter().flat_map(Nodes::all).filter_map(|own| {
            // `gid://gitlab/Ci::Build/12`.
            let id = own.id?.rsplit('/').next()?.parse().ok()?;
            Some(FailedJob { id, name: own.name.unwrap_or_default() })
        });
        Pipeline {
            failed_jobs: if state == PipelineState::Failed { jobs.collect() } else { Vec::new() },
            finished_at_unix_ms: self.finished_at.as_deref().map(moment),
            state,
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Row {
    iid: String,
    title: String,
    #[serde(default)]
    draft: bool,
    state: String,
    source_branch: String,
    target_branch: String,
    source_project_id: Option<u64>,
    target_project_id: Option<u64>,
    #[serde(default)]
    updated_at: String,
    #[serde(default)]
    conflicts: bool,
    resolvable_discussions_count: Option<u32>,
    resolved_discussions_count: Option<u32>,
    author: Option<Person>,
    head_pipeline: Option<PipelineRow>,
    approved_by: Option<Nodes<Handle>>,
    approvals_left: Option<u32>,
}

impl Row {
    fn summary(self) -> MergeRequestSummary {
        let given = self.approved_by.map_or(0, |own| own.all().count());
        let threads = self.resolvable_discussions_count.unwrap_or(0);
        // The state already tells it.
        let title = self.title.trim();
        let title = title.strip_prefix("Draft:").filter(|_| self.draft).unwrap_or(title);
        MergeRequestSummary {
            number: self.iid.parse().unwrap_or_default(),
            title: title.trim().to_owned(),
            draft: self.draft,
            state: match self.state.as_str() {
                "merged" => MergeRequestState::Merged,
                "closed" => MergeRequestState::Closed,
                _ => MergeRequestState::Open,
            },
            source_branch: self.source_branch,
            target_branch: self.target_branch,
            from_fork: self.source_project_id != self.target_project_id,
            author: self.author.map(Into::into),
            pipeline: self.head_pipeline.as_ref().map(PipelineRow::state),
            approvals: Approvals {
                given: u32::try_from(given).unwrap_or(u32::MAX),
                left: self.approvals_left,
            },
            open_threads: threads.saturating_sub(self.resolved_discussions_count.unwrap_or(0)),
            conflicts: self.conflicts,
            updated_at_unix_ms: moment(&self.updated_at),
        }
    }
}

#[derive(Debug, Deserialize)]
struct Interaction {
    #[serde(default)]
    approved: bool,
    #[serde(default)]
    reviewed: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Reviewer {
    #[serde(flatten)]
    person: Person,
    merge_request_interaction: Option<Interaction>,
}

#[derive(Debug, Default, Deserialize)]
struct Stats {
    additions: u32,
    deletions: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct WholeRow {
    #[serde(flatten)]
    row: Row,
    description: Option<String>,
    diff_stats_summary: Option<Stats>,
    reviewers: Option<Nodes<Reviewer>>,
}

impl WholeRow {
    pub(super) fn whole(mut self) -> MergeRequest {
        let pipeline = self.row.head_pipeline.take().map(PipelineRow::whole);
        let mut summary = self.row.summary();
        summary.pipeline = pipeline.as_ref().map(|own| own.state);
        let stats = self.diff_stats_summary.unwrap_or_default();
        let reviewers = self.reviewers.into_iter().flat_map(Nodes::all).map(|own| {
            let done = own.merge_request_interaction;
            MergeRequestReviewer {
                person: own.person.into(),
                approved: done.as_ref().is_some_and(|own| own.approved),
                reviewed: done.as_ref().is_some_and(|own| own.reviewed),
            }
        });
        MergeRequest {
            summary,
            description: self.description.unwrap_or_default().trim().to_owned(),
            pipeline,
            reviewers: reviewers.collect(),
            added: stats.additions,
            removed: stats.deletions,
        }
    }
}
