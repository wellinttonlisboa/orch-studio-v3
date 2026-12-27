//! Queries of GraphQL.

use domain::MergeRequestView;

const ROW: &str = "iid title draft state sourceBranch targetBranch sourceProjectId \
    targetProjectId updatedAt conflicts resolvableDiscussionsCount resolvedDiscussionsCount \
    author { name username } headPipeline { status } approvedBy(first: 20) { nodes { username } }";

fn row(paid: bool) -> String {
    format!("{ROW}{}", if paid { " approvalsLeft" } else { "" })
}

/// A list, and how many wait.
pub(super) fn list(view: MergeRequestView, paid: bool) -> String {
    let state = if view == MergeRequestView::Merged { "merged" } else { "opened" };
    let row = row(paid);
    let (field, scope) = match view {
        MergeRequestView::Open | MergeRequestView::Merged => ("mergeRequests", ""),
        MergeRequestView::Mine => ("authoredMergeRequests", "projectPath: $path, "),
        MergeRequestView::ToReview => ("reviewRequestedMergeRequests", "projectPath: $path, "),
    };
    let list = format!(
        "list: {field}({scope}state: {state}, sort: UPDATED_DESC, first: 50, after: $after, \
         iids: $numbers) {{ nodes {{ {row} }} pageInfo {{ hasNextPage endCursor }} }}"
    );
    let (of_project, of_person) =
        if scope.is_empty() { (list, String::new()) } else { (String::new(), list) };
    format!(
        "query($id: ID!, $path: String, $after: String, $numbers: [String!]) {{ \
         currentUser {{ \
         mine: authoredMergeRequests(projectPath: $path, state: opened, first: 1) {{ count }} \
         toReview: reviewRequestedMergeRequests(projectPath: $path, state: opened, first: 1) \
         {{ count }} {of_person} }} \
         project(fullPath: $id) {{ open: mergeRequests(state: opened, first: 1) {{ count }} \
         {of_project} }} }}"
    )
}

/// The ones that bring a branch, last one first.
pub(super) fn of_branch(paid: bool) -> String {
    let row = row(paid);
    format!(
        "query($id: ID!, $branches: [String!]) {{ project(fullPath: $id) {{ \
         list: mergeRequests(sourceBranches: $branches, sort: CREATED_DESC, first: 20) \
         {{ nodes {{ {row} }} }} }} }}"
    )
}

/// A whole one.
pub(super) fn one(paid: bool) -> String {
    let row = row(paid).replace(
        "headPipeline { status }",
        "headPipeline { status finishedAt jobs(statuses: FAILED, first: 10) { nodes { id name } } }",
    );
    format!(
        "query($id: ID!, $number: String!) {{ project(fullPath: $id) {{ \
         mergeRequest(iid: $number) {{ {row} description \
         diffStatsSummary {{ additions deletions }} reviewers(first: 20) {{ nodes {{ name username \
         mergeRequestInteraction {{ approved reviewed }} }} }} }} }} }}"
    )
}
