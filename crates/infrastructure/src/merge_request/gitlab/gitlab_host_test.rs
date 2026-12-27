//! The reader of GitLab against a server, and a `glab`, that answer as they do.

use std::sync::{Arc, Mutex};

use application::merge_request::ports::{HostAccess, HostCli, HostLogin, MergeRequestHost};
use application::shared::ports::PortError;
use domain::{
    GitBranchName, HostedProject, MergeRequestSearch, MergeRequestView, NewMergeRequest,
    PipelineState,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::{GitLab, Glab};

type Answer = fn(&str) -> (u16, String);
type Asked = Arc<Mutex<Vec<String>>>;

/// Answers each request with what `answer` gives for its text.
async fn gitlab(answer: Answer) -> (HostAccess, Asked) {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let remote = format!("http://{}/team/portal.git", listener.local_addr().expect("address"));
    let asked = Asked::default();
    let seen = Arc::clone(&asked);
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut request = String::new();
            loop {
                let mut part = vec![0; 8192];
                let read = stream.read(&mut part).await.expect("read");
                request.push_str(&String::from_utf8_lossy(&part[..read]));
                let length = request.split("content-length: ").nth(1);
                let length = length.and_then(|own| own.split("\r\n").next()?.parse().ok());
                let body = request.split_once("\r\n\r\n").map_or(0, |(_, own)| own.len());
                if read == 0 || body >= length.unwrap_or(0) {
                    break;
                }
            }
            let (status, body) = answer(&request);
            seen.lock().expect("lock").push(request);
            let more = if status == 302 { "location: http://127.0.0.1:1/x\r\n" } else { "" };
            let head = format!(
                "HTTP/1.1 {status} X\r\n{more}content-length: {}\r\nconnection: close\r\n\r\n",
                body.len()
            );
            stream.write_all(format!("{head}{body}").as_bytes()).await.expect("write");
        }
    });
    let project = HostedProject::from_remote(&remote).expect("project");
    (HostAccess { project, login: HostLogin::Key("the-key".to_owned()) }, asked)
}

fn reader() -> GitLab {
    GitLab::new(Arc::new(Glab::default())).expect("reader")
}

fn code(error: &PortError) -> (&str, &str) {
    error.message()
}

fn row(number: u32, more: &str) -> String {
    format!(
        r#"{{"iid":"{number}","title":"Draft: Filter","draft":true,"state":"opened",
        "sourceBranch":"feat/a","targetBranch":"main","sourceProjectId":3,"targetProjectId":3,
        "updatedAt":"2026-12-27T10:00:00Z","conflicts":false,"resolvableDiscussionsCount":4,
        "resolvedDiscussionsCount":1,"author":{{"name":"Ana","username":"ana"}},
        "headPipeline":{{"status":"FAILED"}},"approvedBy":{{"nodes":[{{"username":"rui"}}]}}{more}}}"#
    )
}

/// A server of the free edition, that does not know which approvals are left.
fn free(request: &str) -> (u16, String) {
    if request.contains("approvalsLeft") {
        let message = "Field 'approvalsLeft' doesn't exist on type 'MergeRequest'";
        return (200, format!(r#"{{"errors":[{{"message":"{message}"}}]}}"#));
    }
    if request.contains("GET /api/v4/projects/team%2Fportal/merge_requests?") {
        let found = if request.contains("source_branch=") { "[]" } else { r#"[{"iid":87}]"# };
        return (200, found.to_owned());
    }
    let list = format!(
        r#"{{"nodes":[{}],"pageInfo":{{"hasNextPage":true,"endCursor":"abc"}}}}"#,
        row(87, "")
    );
    let person = format!(r#"{{"mine":{{"count":2}},"toReview":{{"count":1}},"list":{list}}}"#);
    let project = format!(r#"{{"open":{{"count":4}},"list":{list}}}"#);
    (200, format!(r#"{{"data":{{"currentUser":{person},"project":{project}}}}}"#))
}

#[tokio::test]
async fn a_list_has_what_the_free_edition_knows() {
    let (access, asked) = gitlab(free).await;
    let search = MergeRequestSearch { text: "filter it".to_owned(), ..Default::default() };
    let page = reader().search(&access, &search).await.expect("list");
    assert_eq!((page.counts.open, page.counts.mine, page.counts.to_review), (4, 2, 1));
    assert_eq!(page.next.as_deref(), Some("abc"));
    let own = &page.merge_requests[0];
    assert_eq!((own.number, own.title.as_str(), own.draft), (87, "Filter", true));
    assert_eq!((own.approvals.given, own.approvals.left, own.open_threads), (1, None, 3));
    assert_eq!((own.pipeline, own.from_fork), (Some(PipelineState::Failed), false));
    let all = asked.lock().expect("lock").join("\n---\n");
    assert!(all.contains("private-token: the-key"), "{all}");
    assert!(all.contains("in=title&search=filter%20it "), "{all}");
    assert!(!all.contains("source_branch="), "{all}");
    assert!(all.contains(r#""numbers":["87"]"#), "{all}");
}

#[tokio::test]
async fn a_branch_of_somebody_else_with_the_same_name_is_another_one() {
    fn both(_: &str) -> (u16, String) {
        let fork = row(90, "").replace(r#""sourceProjectId":3"#, r#""sourceProjectId":8"#);
        let old = row(86, "").replace("opened", "closed");
        let nodes = [fork, old, row(80, r#","approvalsLeft":1"#)].join(",");
        (200, format!(r#"{{"data":{{"project":{{"list":{{"nodes":[{nodes}]}}}}}}}}"#))
    }
    let (access, _) = gitlab(both).await;
    let own = reader().of_branch(&access, "feat/a").await.expect("read").expect("one");
    assert_eq!((own.number, own.approvals.left), (80, Some(1)));
    assert_eq!(reader().of_branch(&access, "feat/b").await.expect("read"), None);
}

fn missing(_: &str) -> (u16, String) {
    (200, r#"{"data":{"project":null}}"#.to_owned())
}

#[tokio::test]
async fn a_whole_one_tells_who_reviews_and_what_failed() {
    fn whole(_: &str) -> (u16, String) {
        let more = r#","description":" a ","diffStatsSummary":{"additions":148,"deletions":32},
            "reviewers":{"nodes":[{"name":"Rui","username":"rui",
            "mergeRequestInteraction":{"approved":true,"reviewed":true}}]}"#;
        let own = row(87, more).replace(
            r#"{"status":"FAILED"}"#,
            r#"{"status":"FAILED","finishedAt":"2026-12-27T10:00:00Z",
            "jobs":{"nodes":[{"id":"gid://gitlab/Ci::Build/12","name":"test"}]}}"#,
        );
        (200, format!(r#"{{"data":{{"project":{{"mergeRequest":{own}}}}}}}"#))
    }
    let (access, _) = gitlab(whole).await;
    let own = reader().read(&access, 87).await.expect("read");
    assert_eq!((own.added, own.removed, own.description.as_str()), (148, 32, "a"));
    assert!(own.reviewers[0].approved);
    let pipeline = own.pipeline.expect("pipeline");
    assert_eq!(
        (pipeline.failed_jobs[0].id, own.summary.pipeline),
        (12, Some(PipelineState::Failed))
    );

    let (access, _) = gitlab(missing).await;
    let error = reader().read(&access, 87).await.expect_err("missing");
    assert_eq!(code(&error), ("merge_request.project_not_found", "team/portal"));
}

fn code_pages(request: &str) -> (u16, String) {
    let page = request.split(' ').nth(1).unwrap_or_default();
    let body = if page.contains("/diffs?") {
        return (404, "{}".to_owned());
    } else if page.ends_with("/changes") {
        r#"{"changes":[{"old_path":"a.ts","new_path":"b.ts","diff":"@@ -1 +1 @@\n-a\n+b\n"}]}"#
    } else if page.contains("/commits?") {
        r#"[{"short_id":"abc","title":"One","author_name":"Ana"}]"#
    } else {
        r#"[{"id":"t1","notes":[{"body":"Why?","author":{"name":"Ana"},"resolvable":true,
            "resolved":false,"position":{"new_path":"b.ts","old_path":"a.ts","new_line":1}},
            {"body":"changed this line","system":true,"author":{"name":"Rui"}}]},
          {"id":"t2","notes":[{"body":"approved","system":true,"author":{"name":"Rui"}}]},
          {"id":"t3","notes":[{"body":"Nice","author":{"name":"Rui"},"resolvable":false}]}]"#
    };
    (200, body.to_owned())
}

#[tokio::test]
async fn the_code_comes_with_what_people_said_and_apart_what_happened() {
    let (access, _) = gitlab(code_pages).await;
    let own = reader().code(&access, 87).await.expect("code");
    assert_eq!(
        (own.files[0].previous_path.as_deref(), own.files[0].counts()),
        (Some("a.ts"), (1, 1))
    );
    let waits: Vec<_> = own.threads.iter().map(|own| (own.id.as_str(), own.waits())).collect();
    assert_eq!(waits, [("t1", true), ("t3", false)]);
    assert_eq!((own.threads[0].notes.len(), own.activity.len(), own.cut), (1, 1, false));
    assert_eq!(own.threads[0].place.as_ref().and_then(|own| own.new_line), Some(1));
}

#[tokio::test]
async fn a_new_one_is_opened_and_a_refusal_is_told_in_the_words_of_gitlab() {
    let branch = |own: &str| GitBranchName::new(own).expect("branch");
    let new = NewMergeRequest::new("Filter", "a", branch("feat/a"), branch("main"), true);
    let new = new.expect("new");
    let (access, asked) = gitlab(|_| (201, r#"{"iid":88}"#.to_owned())).await;
    assert_eq!(reader().open(&access, &new).await.expect("open"), 88);
    let request = asked.lock().expect("lock").join("");
    assert!(
        request.starts_with("POST /api/v4/projects/team%2Fportal/merge_requests "),
        "{request}"
    );
    assert!(request.contains(r#""title":"Draft: Filter""#), "{request}");

    let (access, _) = gitlab(|_| (409, r#"{"message":["Another open one"]}"#.to_owned())).await;
    let error = reader().open(&access, &new).await.expect_err("refused");
    assert_eq!(code(&error), ("merge_request.refused", "Another open one"));
}

#[tokio::test]
async fn a_refusal_has_a_code_and_the_key_follows_no_redirect() {
    for (answer, expected) in [
        ((|_| (401, String::new())) as Answer, "merge_request.key_refused"),
        (|_| (403, String::new()), "merge_request.forbidden"),
        (|_| (404, String::new()), "merge_request.not_found"),
        (|_| (302, String::new()), "merge_request.moved"),
        (|_| (500, String::new()), "merge_request.unexpected_answer"),
        (|_| (200, "<html>".to_owned()), "merge_request.unexpected_answer"),
    ] {
        let (access, asked) = gitlab(answer).await;
        let error = reader().person(&access).await.expect_err(expected);
        assert_eq!(code(&error).0, expected);
        assert_eq!(asked.lock().expect("lock").len(), 1);
    }
}

/// Answers as `glab api --include` does, and writes down how it was called.
#[cfg(unix)]
const GLAB: &str = r#"#!/bin/sh
echo "$@ token=$GITLAB_TOKEN" >> "$0.calls"
case "$2" in
  user) printf 'HTTP/2.0 200 OK\nA: b\r\n\r\n{"name":"Ana","username":"ana"}' ;;
  *merge_requests) cat >> "$0.calls"; printf 'HTTP/2.0 201 Created\n\n{"iid":88}' ;;
  *trace) printf 'HTTP/2.0 404 Not Found\n\n{}'; echo 'glab: 404' >&2; exit 1 ;;
  *) echo 'dial tcp: no such host' >&2; exit 1 ;;
esac
"#;

#[cfg(unix)]
#[tokio::test]
async fn who_entered_through_glab_needs_no_key() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("folder");
    let file = dir.path().join("glab");
    std::fs::write(&file, GLAB).expect("write");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755)).expect("mode");
    let glab = Arc::new(Glab::at(file.to_str().expect("path")));
    let project = HostedProject::from_remote("git@gitlab.example.com:team/portal.git");
    let project = project.expect("project");
    for _ in 0..2 {
        let person = glab.person(&project.host).await.expect("person");
        assert_eq!(person.username, "ana");
    }
    let access = HostAccess { project, login: HostLogin::Cli };
    let reader = GitLab::new(glab).expect("reader");
    let branch = |own: &str| GitBranchName::new(own).expect("branch");
    let new = NewMergeRequest::new("Filter", "", branch("feat/a"), branch("main"), false);
    assert_eq!(reader.open(&access, &new.expect("new")).await.expect("open"), 88);
    let error = reader.job_log(&access, 3).await.expect_err("missing");
    assert_eq!(code(&error).0, "merge_request.not_found");
    let search = MergeRequestSearch { view: MergeRequestView::Mine, ..Default::default() };
    let error = reader.search(&access, &search).await.expect_err("no network");
    assert_eq!(code(&error), ("merge_request.unreachable", "gitlab.example.com"));

    let calls = std::fs::read_to_string(dir.path().join("glab.calls")).expect("calls");
    assert_eq!(calls.matches("api user --hostname gitlab.example.com").count(), 1, "{calls}");
    assert!(calls.contains(r#""source_branch":"feat/a""#), "{calls}");
    assert!(calls.contains("token=\n"), "{calls}");
}
