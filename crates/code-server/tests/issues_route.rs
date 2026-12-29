//! Issues of a tracker that become cards.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::Path;
use std::sync::{Arc, Mutex};

use application::issue::ports::{IssuePage, IssueTracker, TrackerAccess, TrackerAccount};
use application::shared::ports::PortError;
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use bootstrap::{Runtime, TestDoubles};
use domain::{
    DisplayName, Issue, IssueComment, IssueFilters, IssueSearch, IssueState, IssueSummary, Project,
    ProjectId, ProjectPath, TrackedProject,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const HERE: &str = "https://redmine.example.com";

/// A tracker with one issue, that takes one key.
#[derive(Default)]
struct Tracker {
    description: Mutex<String>,
    comment: Mutex<String>,
    asked: Mutex<Vec<String>>,
}

impl Tracker {
    fn takes(&self, access: &TrackerAccess) -> Result<(), PortError> {
        let host = access.address.host().to_owned();
        self.asked.lock().expect("lock").push(host.clone());
        if access.key == "good" {
            return Ok(());
        }
        Err(PortError::Refused { code: "issue.key_refused", subject: host })
    }

    fn write(&self, description: &str, comment: &str) {
        description.clone_into(&mut self.description.lock().expect("lock"));
        comment.clone_into(&mut self.comment.lock().expect("lock"));
    }

    fn issue(&self) -> Issue {
        Issue {
            summary: IssueSummary {
                number: 4190,
                title: "Last page is cut".to_owned(),
                kind: "Defeito".to_owned(),
                state: IssueState { name: "Nova".to_owned(), closed: false },
                assignee: None,
            },
            description: self.description.lock().expect("lock").clone(),
            priority: None,
            version: None,
            due_date: None,
            author: "Ana".to_owned(),
            opened_at_unix_ms: 0,
            attachments: Vec::new(),
            comments: vec![IssueComment {
                id: 1,
                author: "Rui".to_owned(),
                text: self.comment.lock().expect("lock").clone(),
                written_at_unix_ms: 0,
            }],
        }
    }
}

#[async_trait::async_trait]
impl IssueTracker for Tracker {
    async fn account(&self, access: &TrackerAccess) -> Result<TrackerAccount, PortError> {
        self.takes(access)?;
        let projects = vec![TrackedProject { id: 3, name: "Portal".to_owned() }];
        Ok(TrackerAccount { person: "Ana".to_owned(), projects })
    }

    async fn filters(&self, access: &TrackerAccess, _: u64) -> Result<IssueFilters, PortError> {
        self.takes(access).map(|()| IssueFilters::default())
    }

    async fn search(
        &self,
        access: &TrackerAccess,
        _: u64,
        _: &IssueSearch,
    ) -> Result<IssuePage, PortError> {
        self.takes(access)?;
        Ok(IssuePage { issues: vec![self.issue().summary], total: 1, page_size: 50 })
    }

    async fn read(&self, access: &TrackerAccess, _: u64) -> Result<Issue, PortError> {
        self.takes(access).map(|()| self.issue())
    }
}

async fn call(app: &Router, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    let uri = format!("/api/projects/demo/{path}");
    let body = if body.is_null() { Body::empty() } else { Body::from(body.to_string()) };
    let request = Request::builder().method(method).uri(uri);
    let request = request.header("content-type", "application/json").body(body).expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

/// The computer of a person, with the same project folder and tracker as the others.
async fn computer(dir: &Path, name: &str, tracker: &Arc<Tracker>) -> Router {
    std::fs::create_dir_all(dir.join("demo/.code")).expect("folder");
    let issue_tracker: Option<Arc<dyn IssueTracker>> = Some(tracker.clone());
    let doubles = TestDoubles { issue_tracker, ..TestDoubles::default() };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.join(name), doubles).await;
    let runtime = runtime.expect("runtime");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(dir.join("demo").display().to_string()).expect("path"),
    );
    runtime.projects().save(&project.expect("project")).await.expect("save");
    support::local_client_router(Arc::new(runtime))
}

fn source(address: &str) -> Value {
    json!({
        "address": address,
        "project": { "id": 3, "name": "Portal" },
        "card_labels": [{ "kind": "Defeito", "label_id": "bug" }],
    })
}

async fn connect(app: &Router) {
    call(app, "PUT", "issue-source", source(HERE)).await;
    let key = json!({ "address": HERE, "key": "good" });
    let (status, account) = call(app, "PUT", "issue-source/key", key).await;
    assert_eq!((status, &account["person"]), (StatusCode::OK, &json!("Ana")));
}

#[tokio::test]
async fn an_issue_becomes_one_card_that_knows_when_the_issue_changes() {
    let dir = TempDir::new().expect("temp");
    let tracker = Arc::new(Tracker::default());
    tracker.write("It is cut", "Here too");
    let app = computer(dir.path(), "ana", &tracker).await;
    let (_, refused) = call(&app, "GET", "issues", Value::Null).await;
    assert_eq!(refused["code"], "issue.not_connected");
    connect(&app).await;

    let (status, card) = call(&app, "POST", "issues/4190/card", json!({})).await;
    assert_eq!(status, StatusCode::OK, "{card}");
    assert_eq!((&card["label_ids"], &card["stage"]), (&json!(["bug"]), &json!("specify")));
    assert_eq!(card["description"], "It is cut");
    let (status, again) = call(&app, "POST", "issues/4190/card", json!({})).await;
    assert_eq!((status, &again["code"]), (StatusCode::CONFLICT, &json!("issue.already_card")));
    let (_, list) = call(&app, "GET", "issues?state=open&person=", Value::Null).await;
    assert_eq!(list["issues"][0]["card"]["id"], card["id"]);

    let own = format!("cards/{}/issue", card["id"].as_str().expect("id"));
    let (_, same) = call(&app, "GET", &own, Value::Null).await;
    assert_eq!((&same["change"], &same["state"]["name"]), (&Value::Null, &json!("Nova")));

    tracker.write("It is cut in half", "Here too");
    let (_, changed) = call(&app, "GET", &own, Value::Null).await;
    assert_eq!(changed["change"]["description_before"], "It is cut");
    assert_eq!(changed["card_was_edited"], false);
    call(&app, "POST", &own, json!({ "take": false })).await;
    let (_, kept) = call(&app, "GET", &own, Value::Null).await;
    assert_eq!(kept["change"], Value::Null);
    let (_, board) = call(&app, "GET", "board", Value::Null).await;
    assert_eq!(board["cards"][0]["description"], "It is cut");

    tracker.write("Fixed text", "Another");
    let (status, _) = call(&app, "POST", &own, json!({ "take": true })).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, board) = call(&app, "GET", "board", Value::Null).await;
    assert_eq!(board["cards"][0]["description"], "Fixed text");

    // A card that is gone leaves its issue free.
    let of_card = format!("cards/{}", card["id"].as_str().expect("id"));
    call(&app, "DELETE", &of_card, Value::Null).await;
    let (_, list) = call(&app, "GET", "issues", Value::Null).await;
    assert_eq!(list["issues"][0]["card"], Value::Null);
}

#[tokio::test]
async fn the_team_gets_the_link_but_neither_the_key_nor_the_comments() {
    let dir = TempDir::new().expect("temp");
    let tracker = Arc::new(Tracker::default());
    tracker.write("It is cut", "only for the team");
    let ana = computer(dir.path(), "ana", &tracker).await;
    connect(&ana).await;
    let (_, card) = call(&ana, "POST", "issues/4190/card", json!({})).await;
    for file in ["issues.json", "card-issues.json", "board.json"] {
        let text = std::fs::read_to_string(dir.path().join("demo/.code").join(file)).expect(file);
        assert!(!text.contains("good") && !text.contains("only for the team"), "{file}: {text}");
    }

    let rui = computer(dir.path(), "rui", &tracker).await;
    let (_, seen) = call(&rui, "GET", "issue-source", Value::Null).await;
    assert_eq!((&seen["key"], &seen["project"]["name"]), (&json!("missing"), &json!("Portal")));
    let own = format!("cards/{}/issue", card["id"].as_str().expect("id"));
    let (_, unread) = call(&rui, "GET", &own, Value::Null).await;
    assert_eq!((&unread["number"], &unread["unread"]), (&json!(4190), &json!("issue.missing_key")));
    assert_eq!(unread["page"], format!("{HERE}/issues/4190"));
}

#[tokio::test]
async fn a_key_only_goes_to_the_address_that_a_person_confirmed() {
    let dir = TempDir::new().expect("temp");
    let tracker = Arc::new(Tracker::default());
    let app = computer(dir.path(), "ana", &tracker).await;
    call(&app, "PUT", "issue-source", source(HERE)).await;
    let bad = json!({ "address": HERE, "key": "bad" });
    let (_, refused) = call(&app, "PUT", "issue-source/key", bad).await;
    assert_eq!(refused["code"], "issue.key_refused");
    let (_, own) = call(&app, "GET", "issue-source", Value::Null).await;
    assert_eq!(own["key"], "missing", "a refused key is not kept");
    connect(&app).await;

    // Somebody changed the address in the repository.
    let file = dir.path().join("demo/.code/issues.json");
    let text = std::fs::read_to_string(&file).expect("read");
    std::fs::write(&file, text.replace("redmine.example.com", "other.example.com")).expect("write");
    tracker.asked.lock().expect("lock").clear();
    let (_, own) = call(&app, "GET", "issue-source", Value::Null).await;
    assert_eq!((&own["key"], &own["previous_address"]), (&json!("address_changed"), &json!(HERE)));
    let (_, refused) = call(&app, "GET", "issues", Value::Null).await;
    assert_eq!(refused["code"], "issue.missing_key");
    let stale = json!({ "address": HERE, "key": null });
    let (_, refused) = call(&app, "PUT", "issue-source/key", stale).await;
    assert_eq!(refused["code"], "issue.address_changed");
    assert!(tracker.asked.lock().expect("lock").is_empty(), "nothing went to the new address");

    let yes = json!({ "address": "https://other.example.com", "key": null });
    let (status, _) = call(&app, "PUT", "issue-source/key", yes).await;
    assert_eq!(status, StatusCode::OK);
    let (_, own) = call(&app, "GET", "issue-source", Value::Null).await;
    assert_eq!(own["key"], "kept");

    let (status, own) = call(&app, "PUT", "issue-source", source("https://a@b.com")).await;
    assert_eq!((status, &own["code"]), (StatusCode::BAD_REQUEST, &json!("issue.invalid_address")));
}
