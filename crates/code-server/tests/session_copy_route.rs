//! Conversations that work in a copy of their project.

#![allow(unused_crate_dependencies)]

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use application::shared::ports::PortError;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use domain::{AgentTask, DisplayName, Project, ProjectId, ProjectPath};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, HeadlessInvocation, Monologue, PlainTextReader,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

const SESSIONS: &str = "/api/projects/demo/agent-sessions";

fn git(folder: &Path, args: &[&str]) {
    let own = ["-c", "user.name=Test", "-c", "user.email=test@example.com"];
    let done = Command::new("git").args(own).args(args).current_dir(folder).output().expect("git");
    assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

/// Leaves what it was asked in a file.
struct Listening(PathBuf);

#[async_trait::async_trait]
impl AgentCommands for Listening {
    async fn command_for(&self, task: &AgentTask, _: &Path) -> Result<AgentCommand, PortError> {
        std::fs::write(&self.0, &task.prompt).expect("asked");
        // Asked about a conflict, it proposes something for the first one.
        let id = task.prompt.split("\n## ").nth(1).and_then(|own| own.split('\n').next());
        let item = json!([{ "id": id, "text": "medium", "why": "Between the two" }]);
        let answer = self.0.with_extension("answer");
        let said = id.map_or_else(String::new, |_| format!("```code-merge\n{item}\n```\n"));
        std::fs::write(&answer, said).expect("answer");
        let dialogue = Box::new(Monologue(Box::new(PlainTextReader::default())));
        let args = vec![answer.to_string_lossy().into_owned()];
        let invocation = HeadlessInvocation::with_args(args);
        Ok(AgentCommand { program: "cat".into(), invocation, dialogue })
    }
}

async fn demo(dir: &TempDir) -> axum::Router {
    let place = dir.path().join("ws");
    std::fs::create_dir_all(&place).expect("folder");
    let doubles = TestDoubles {
        agent_commands: Some(Arc::new(Listening(dir.path().join("asked")))),
        ..TestDoubles::default()
    };
    let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles);
    let runtime = runtime.await.expect("runtime");
    let project = Project::with_default_catalog(
        ProjectId::new("demo").expect("id"),
        DisplayName::new("Demo").expect("name"),
        ProjectPath::new(place.to_string_lossy().into_owned()).expect("path"),
    );
    runtime.projects().save(&project.expect("project")).await.expect("save");
    support::local_client_router(Arc::new(runtime))
}

async fn call(app: &axum::Router, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .expect("request");
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let bytes = response.into_body().collect().await.expect("body").to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

async fn with_copy(app: &axum::Router) -> (StatusCode, Value) {
    let body = json!({ "title": "Dark theme", "provider_slug": "codex", "separate_copy": true });
    call(app, "POST", SESSIONS, body).await
}

/// The folder of the only copy.
fn copy_of(project: &Path) -> std::path::PathBuf {
    let mut found = std::fs::read_dir(project.join(".code/worktrees")).expect("copies");
    found.next().expect("one copy").expect("entry").path()
}

#[tokio::test]
async fn what_a_conversation_did_in_its_copy_goes_to_the_project() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");

    let (status, refused) = with_copy(&app).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(refused["code"], "session.copy_needs_commit");
    // Nothing is left of the conversation that could not begin.
    assert_eq!(call(&app, "GET", SESSIONS, Value::Null).await.1, json!([]));

    std::fs::write(project.join("theme.css"), "light\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (status, session) = with_copy(&app).await;
    assert_eq!(status, StatusCode::OK, "{session}");
    let branch = session["copy_branch"].as_str().expect("branch");
    assert!(branch.starts_with("chat/dark-theme-"), "{branch}");

    std::fs::write(copy_of(&project).join("theme.css"), "dark\n").expect("write");
    let copy = format!("/api/agent-sessions/{}/copy", session["id"].as_str().expect("id"));
    let (_, changes) = call(&app, "GET", &copy, Value::Null).await;
    assert_eq!(
        (&changes["files"][0]["path"], &changes["commits"]),
        (&json!("theme.css"), &json!(0))
    );
    let theme = || std::fs::read_to_string(project.join("theme.css")).expect("theme");
    assert_eq!(theme(), "light\n");

    let close = format!("{copy}/close");
    assert_eq!(call(&app, "POST", &close, json!({ "bring": true })).await.0, StatusCode::OK);
    assert_eq!(theme(), "dark\n");
    let own = format!("{SESSIONS}/{}", session["id"].as_str().expect("id"));
    assert_eq!(call(&app, "GET", &own, Value::Null).await.1["copy_branch"], Value::Null);
    let (status, gone) = call(&app, "POST", &close, json!({ "bring": true })).await;
    assert_eq!((status, &gone["code"]), (StatusCode::NOT_FOUND, &json!("session.copy_not_found")));
}

#[tokio::test]
async fn the_copy_goes_away_with_its_conversation() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");
    std::fs::write(project.join("a"), "a\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (_, session) = with_copy(&app).await;
    let place = copy_of(&project);
    std::fs::write(place.join("a"), "b\n").expect("write");
    let own = format!("{SESSIONS}/{}", session["id"].as_str().expect("id"));
    assert_eq!(call(&app, "DELETE", &own, Value::Null).await.0, StatusCode::OK);
    assert!(!place.exists());
    assert_eq!(std::fs::read_to_string(project.join("a")).expect("a"), "a\n");
}

#[tokio::test]
async fn a_file_mentioned_in_a_copy_is_the_one_of_the_copy() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");
    std::fs::write(project.join("theme.css"), "light\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (_, session) = with_copy(&app).await;
    let copy = copy_of(&project);
    std::fs::write(copy.join("theme.css"), "dark\n").expect("write");
    std::fs::write(copy.join("theme-new.css"), "new\n").expect("write");
    std::fs::write(project.join("theme-notes.md"), "Only the header\n").expect("write");

    let id = session["id"].as_str().expect("id");
    let found = async |more: String| {
        let url = format!("/api/projects/demo/files/found?words=theme{more}");
        let (_, found) = call(&app, "GET", &url, Value::Null).await;
        let found = found.as_array().expect("files").iter();
        let mut found: Vec<_> = found.map(|own| own["name"].clone()).collect();
        found.sort_by_key(ToString::to_string);
        found
    };
    assert_eq!(found(format!("&session={id}")).await, ["theme-new.css", "theme.css"]);
    assert_eq!(found(String::new()).await, ["theme-notes.md", "theme.css"]);

    let file = |path: &str| json!({ "type": "project_file", "path": path, "lines": null });
    let attachments = [file("theme.css"), file("theme-notes.md")];
    let body = json!({ "content": "look", "attachments": attachments });
    let url = format!("{SESSIONS}/{id}/messages");
    let (status, told) = call(&app, "POST", &url, body).await;
    assert_eq!(status, StatusCode::OK, "{told}");
    let asked = std::fs::read_to_string(dir.path().join("asked")).expect("asked");
    assert!(asked.contains("<file path=\"theme.css\">\ndark\n"), "{asked}");
    let notes = "<file path=\"theme-notes.md\" missing-in-your-folder=\"true\">\nOnly the header";
    assert!(asked.contains(notes), "{asked}");
}

#[tokio::test]
async fn a_conflict_ends_as_the_person_decides() {
    let dir = TempDir::new().expect("tempdir");
    let app = demo(&dir).await;
    let project = dir.path().join("ws");
    std::fs::write(project.join("theme.css"), "light\n").expect("write");
    git(&project, &["init", "-q"]);
    git(&project, &["add", "."]);
    git(&project, &["commit", "-qm", "first"]);
    let (_, session) = with_copy(&app).await;
    std::fs::write(copy_of(&project).join("theme.css"), "dark\n").expect("write");
    std::fs::write(project.join("theme.css"), "grey\n").expect("write");

    let copy = format!("/api/agent-sessions/{}/copy", session["id"].as_str().expect("id"));
    let merge = format!("{copy}/merge");
    let (close, bring) = (format!("{copy}/close"), json!({ "bring": true }));
    let (_, refused) = call(&app, "POST", &close, bring.clone()).await;
    assert_eq!(refused["code"], "session.copy_conflict");
    let (_, found) = call(&app, "GET", &merge, Value::Null).await;
    let conflict = &found["conflicts"][0]["lines"][0];
    let sides = [&conflict["before"], &conflict["project"], &conflict["conversation"]];
    assert_eq!(sides, ["light\n", "grey\n", "dark\n"]);

    let (status, told) =
        call(&app, "POST", &format!("{merge}/ask"), json!({ "conflicts": [] })).await;
    assert_eq!(status, StatusCode::OK, "{told}");
    let own = format!("{SESSIONS}/{}", session["id"].as_str().expect("id"));
    let mut work = Value::Null;
    for _ in 0..200 {
        if call(&app, "GET", &own, Value::Null).await.1["run"].is_null() {
            work = call(&app, "GET", &merge, Value::Null).await.1["work"].clone();
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(work["asked"], json!([conflict["id"]]));
    let answer = json!({ "type": "text", "text": "medium" });
    let proposal = json!({ "id": conflict["id"], "answer": answer, "why": "Between the two" });
    assert_eq!((&work["proposals"][0], &work["choices"]), (&proposal, &json!([])));
    let (_, refused) = call(&app, "POST", &close, bring.clone()).await;
    assert_eq!(refused["code"], "session.copy_conflict", "nobody took it yet");
    assert_eq!(call(&app, "GET", &copy, Value::Null).await.1["is_merging"], true);

    let take = json!({ "choices": [{ "id": conflict["id"], "answer": { "type": "proposed" } }] });
    call(&app, "PUT", &format!("{merge}/choices"), take).await;
    let ask = call(&app, "POST", &format!("{merge}/ask"), json!({ "conflicts": [] })).await;
    assert_eq!(ask.1["code"], "session.nothing_to_ask");
    assert_eq!(call(&app, "POST", &close, bring).await.0, StatusCode::OK);
    assert_eq!(std::fs::read_to_string(project.join("theme.css")).expect("css"), "medium\n");
}
