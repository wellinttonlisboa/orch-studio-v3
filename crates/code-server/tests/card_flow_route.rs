//! A card from its spec to its review, with a program in the place of the agent.

#![allow(unused_crate_dependencies)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;

use application::board::ports::CardReviewChecksRunner;
use application::shared::ports::PortError;
use axum::Router;
use axum::body::Body;
use bootstrap::{Runtime, TestDoubles};
use code_server::keep_after_agents;
use domain::{
    AgentTask, DisplayName, Project, ProjectId, ProjectPath, ReviewFinding, TestLevel,
    TestLevelResult,
};
use http::{Request, StatusCode};
use http_body_util::BodyExt;
use infrastructure::agent::{
    AgentCommand, AgentCommands, HeadlessInvocation, Monologue, PlainTextReader,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

/// Answers what the file `answer` has, and leaves what it was asked in the file `asked`.
struct Agent(PathBuf);

#[async_trait::async_trait]
impl AgentCommands for Agent {
    async fn command_for(
        &self,
        task: &AgentTask,
        _: &std::path::Path,
    ) -> Result<AgentCommand, PortError> {
        std::fs::write(self.0.join("asked"), &task.prompt).expect("asked");
        // One answer for each run, when they go one after the other.
        for turn in 1..=9 {
            let next = self.0.join(format!("answer{turn}"));
            if next.exists() {
                std::fs::rename(next, self.0.join("answer")).expect("answer");
                std::fs::write(self.0.join(format!("asked{turn}")), &task.prompt).expect("asked");
                break;
            }
        }
        let dialogue = Box::new(Monologue(Box::new(PlainTextReader::default())));
        let invocation = HeadlessInvocation::with_args(Vec::new());
        Ok(AgentCommand { program: self.0.join("agent.sh"), invocation, dialogue })
    }
}

struct PassingChecks;

#[async_trait::async_trait]
impl CardReviewChecksRunner for PassingChecks {
    async fn run_test_run(&self, _directory: &str) -> Result<Vec<TestLevelResult>, PortError> {
        Ok(vec![TestLevelResult::new(TestLevel::Unit, 1, 0, 0, "passed")])
    }

    async fn run_code_scan(&self, _directory: &str) -> Result<Vec<ReviewFinding>, PortError> {
        Ok(Vec::new())
    }
}

struct Studio {
    app: Router,
    dir: TempDir,
    card: String,
    after: tokio::task::JoinHandle<()>,
}

impl Drop for Studio {
    fn drop(&mut self) {
        self.after.abort();
    }
}

impl Studio {
    async fn new(card_size: &str) -> Self {
        let dir = TempDir::new().expect("tempdir");
        let workspace = dir.path().join("ws");
        std::fs::create_dir_all(workspace.join(".code")).expect("workspace");
        std::fs::write(workspace.join(".code/constitution.md"), "Amounts in cents.").expect("own");
        let script = dir.path().join("agent.sh");
        let answer = dir.path().join("answer");
        std::fs::write(&script, format!("#!/bin/sh\ncat '{}'\n", answer.display())).expect("sh");
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        let doubles = TestDoubles {
            agent_commands: Some(Arc::new(Agent(dir.path().to_path_buf()))),
            review_checks: Some(Arc::new(PassingChecks)),
            ..TestDoubles::default()
        };
        let runtime = Runtime::bootstrap_with_test_doubles(dir.path().join("cfg"), doubles).await;
        let runtime = Arc::new(runtime.expect("bootstrap"));
        let project = Project::with_default_catalog(
            ProjectId::new("demo").expect("id"),
            DisplayName::new("Demo").expect("name"),
            ProjectPath::new(workspace.to_string_lossy().into_owned()).expect("path"),
        );
        runtime.projects().save(&project.expect("project")).await.expect("save");
        let after = tokio::spawn(keep_after_agents(Arc::clone(&runtime)));
        let app = support::local_client_router(runtime);
        let mut studio = Self { app, dir, card: String::new(), after };
        let body = json!({ "title": "Discount", "card_size": card_size });
        let (_, card) = studio.send("POST", "/api/projects/demo/cards", body).await;
        card["id"].as_str().expect("id").clone_into(&mut studio.card);
        studio
    }

    async fn send(&self, method: &str, uri: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .expect("request");
        let response = self.app.clone().oneshot(request).await.expect("response");
        let status = response.status();
        let bytes = response.into_body().collect().await.expect("collect").to_bytes();
        (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
    }

    async fn card(&self, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
        self.send(method, &format!("/api/projects/demo/cards/{}/{path}", self.card), body).await
    }

    /// Runs a stage and tells what the agent was asked.
    async fn run(&self, stage: &str, answer: &str) -> String {
        self.answer(answer);
        let body = json!({ "provider_slug": "mock", "stage": stage });
        let (status, said) = self.card("POST", "runs", body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        self.idle().await
    }

    /// Runs a check and tells what the agent was asked.
    async fn check(&self, check: &str, answer: &str) -> String {
        self.answer(answer);
        let body = json!({ "provider_slug": "mock", "check": check });
        let (status, said) = self.card("POST", "runs", body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        self.idle().await
    }

    fn answer(&self, answer: &str) {
        std::fs::write(self.dir.path().join("answer"), answer).expect("answer");
    }

    async fn idle(&self) -> String {
        for _ in 0..100 {
            if self.card("GET", "runs", Value::Null).await.1.is_null() {
                return std::fs::read_to_string(self.dir.path().join("asked")).expect("asked");
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("the run did not finish");
    }

    async fn next(&self) -> Value {
        self.card("GET", "reconcile", Value::Null).await.1["next_activity"].clone()
    }
}

const TASKS: &str = "```code-artifact:tasks.md\n## Phase 1: Discount\n\
    - [ ] T001 [US1] Calculate the discount in src/discount.ts (FR-001)\n```";

#[tokio::test]
async fn each_stage_receives_what_the_ones_before_it_wrote() {
    let studio = Studio::new("large").await;
    let asked =
        studio.run("specify", "```code-artifact:spec.md\n- **FR-001**: Up to 15%\n```").await;
    assert!(asked.contains("Amounts in cents."), "the constitution of the project");
    assert_eq!(studio.next().await, json!({ "kind": "await_human_gate", "gate": "spec" }));
    studio.card("POST", "gates/approve", json!({ "gate": "spec" })).await;

    let plan = "```code-artifact:plan.md\n## Summary\n\nIn the domain.\n```\n\
        ```code-artifact:contracts/invoice.md\nThe discount field\n```";
    assert!(studio.run("plan", plan).await.contains("- **FR-001**: Up to 15%"));
    assert_eq!(studio.next().await, json!({ "kind": "run_check", "check": "checklist" }));
    let (_, situation) = studio.card("GET", "reconcile", Value::Null).await;
    assert_eq!(situation["pending_gate"], "plan", "a person may decide without it");
    studio.card("POST", "gates/approve", json!({ "gate": "plan" })).await;
    let asked = studio.run("tasks", TASKS).await;
    assert!(asked.contains("In the domain.") && asked.contains("The discount field"));
    let analysis = "```code-check\n{\"check\":\"analyze\",\"items\":[]}\n```";
    studio.check("analyze", analysis).await;
    assert_eq!(studio.next().await, json!({ "kind": "await_human_gate", "gate": "prompts" }));

    let (_, tasks) = studio.card("GET", "tasks", Value::Null).await;
    assert_eq!(tasks[0]["id"], "T001");
    assert_eq!(tasks[0]["parts"][1]["text"], "- **FR-001**: Up to 15%");
    let words = json!({ "text": "Round half up" });
    let (status, _) = studio.card("PUT", "tasks/T001/guidance", words.clone()).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = studio.card("PUT", "tasks/T009/guidance", words).await;
    assert_eq!((status, &refused["code"]), (StatusCode::NOT_FOUND, &json!("task.not_found")));
    let (_, tasks) = studio.card("GET", "tasks", Value::Null).await;
    assert_eq!(tasks[0]["guidance"], "Round half up");

    studio.card("POST", "gates/approve", json!({ "gate": "prompts" })).await;
    let asked = studio.run("implement", "Done.").await;
    assert!(asked.contains("- T001: Round half up"), "{asked}");
    assert_eq!(studio.next().await, json!({ "kind": "run_check", "check": "converge" }));
}

#[tokio::test]
async fn only_a_person_ticks_the_requirements() {
    let studio = Studio::new("medium").await;
    studio.run("specify", "```code-artifact:spec.md\n- **FR-001**: Up to 15%\n```").await;
    let list = "```code-artifact:checklists/requirements.md\n\
        - [x] CHK001 Is the limit said? [FR-001]\n- [ ] CHK002 For how long? [Gap]\n```";
    let asked = studio.check("checklist", list).await;
    assert!(asked.contains("Check: checklist") && asked.contains("Up to 15%"), "{asked}");
    let (_, checks) = studio.card("GET", "checks", Value::Null).await;
    assert_eq!(checks["checklist"][0]["checked"], false, "the agent does not approve itself");
    assert_eq!(
        (&checks["checklist"][0]["about"], &checks["checklist"][1]["gap"]),
        (&json!("FR-001"), &json!(true))
    );
    let tick = json!({ "checked": true });
    let (status, _) = studio.card("PUT", "checks/checklist/CHK001", tick.clone()).await;
    assert_eq!(status, StatusCode::OK);
    let (status, refused) = studio.card("PUT", "checks/checklist/CHK009", tick).await;
    assert_eq!((status, &refused["code"]), (StatusCode::NOT_FOUND, &json!("checklist.not_found")));
    // Written again, what the person said about the same question stays.
    studio.check("checklist", list).await;
    let (_, checks) = studio.card("GET", "checks", Value::Null).await;
    assert_eq!(checks["checklist"][0]["checked"], true);
    let (_, journey) = studio.card("GET", "reconcile", Value::Null).await;
    assert_eq!(journey["stage"], "specify", "a check does not move the card");
}

#[tokio::test]
async fn what_the_code_misses_becomes_a_task_and_nothing_else_changes() {
    let studio = Studio::new("medium").await;
    for gate in ["spec", "plan"] {
        studio.card("POST", "gates/approve", json!({ "gate": gate })).await;
    }
    studio.run("tasks", TASKS).await;
    let done = TASKS.replace("- [ ]", "- [x]");
    studio.run("implement", &done).await;
    assert_eq!(studio.next().await, json!({ "kind": "run_check", "check": "converge" }));

    let found = "```code-check\n{\"check\":\"converge\",\"summary\":\"One left\",\"items\":[\
        {\"level\":\"gap\",\"title\":\"US1\",\"text\":\"No test\"}]}\n```\n";
    let lost = "```code-artifact:tasks.md\n- [ ] T009 Another plan\n```\n\
        ```code-artifact:spec.md\nMine now\n```";
    let asked = studio.check("converge", &format!("{found}{lost}")).await;
    assert!(asked.contains("## Base of the changes"));
    let (_, tasks) = studio.card("GET", "tasks", Value::Null).await;
    assert_eq!((tasks.as_array().map(Vec::len), &tasks[0]["id"]), (Some(1), &json!("T001")));
    let (_, spec) = studio.card("GET", "artifacts?path=spec.md", Value::Null).await;
    assert_eq!(spec["content"], "");

    let more = done.replace("\n```", "\n## Phase 2: Convergence\n- [ ] T002 [US1] Test it\n```");
    studio.check("converge", &format!("{found}{more}")).await;
    let (_, checks) = studio.card("GET", "checks", Value::Null).await;
    assert_eq!(checks["convergence"]["items"][0]["title"], "US1");
    let (_, tasks) = studio.card("GET", "tasks", Value::Null).await;
    assert_eq!((&tasks[0]["checked"], &tasks[1]["id"]), (&json!(true), &json!("T002")));
    assert_eq!(studio.next().await, json!({ "kind": "run_stage", "stage": "implement" }));
    studio.run("implement", &more.replace("- [ ]", "- [x]")).await;
    let (_, checks) = studio.card("GET", "checks", Value::Null).await;
    assert_eq!(checks["convergence"]["outdated"], true);
}

#[tokio::test]
async fn what_the_agent_finds_in_the_changes_holds_the_verdict() {
    let studio = Studio::new("small").await;
    studio.card("POST", "gates/approve", json!({ "gate": "plan" })).await;
    studio.card("POST", "review/checks", json!({})).await;
    let findings = "```code-findings\n{\"summary\":\"Almost\",\"findings\":[\
        {\"severity\":\"major\",\"title\":\"No limit\",\"file\":\"src/discount.ts\",\"line\":42},\
        {\"severity\":\"minor\",\"title\":\"Slow\"}]}\n```";
    let asked = studio.run("review", findings).await;
    assert!(asked.contains("## Base of the changes"));

    let (_, report) = studio.card("GET", "review", Value::Null).await;
    assert_eq!((&report["code_reviewed"], &report["open_majors"]), (&json!(true), &json!(1)));
    assert_eq!(
        (&report["findings"][0]["id"], &report["findings"][0]["line"]),
        (&json!("review-1"), &json!(42))
    );
    let approve = json!({ "verdict": "approved", "notes": "" });
    let (_, refused) = studio.card("POST", "review/verdict", approve.clone()).await;
    assert_eq!(refused["code"], "review.not_ready");

    // The checks run again and what the agent said stays.
    let (_, report) = studio.card("POST", "review/checks", json!({})).await;
    assert_eq!(report["open_majors"], 1);
    let review = std::fs::read_to_string(
        studio.dir.path().join("ws/.code/specs").join(&studio.card).join("review.md"),
    );
    assert!(review.expect("review").contains("No limit (`src/discount.ts:42`)"));

    let dismissal = "review/findings/review-1/dismissal";
    let (status, _) = studio.card("PUT", dismissal, json!({ "reason": " " })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "a person says why");
    let (status, _) = studio.card("PUT", dismissal, json!({ "reason": "The API does it" })).await;
    assert_eq!(status, StatusCode::OK);
    let (status, card) = studio.card("POST", "review/verdict", approve).await;
    assert_eq!((status, &card["stage"]), (StatusCode::OK, &json!("release")));
}

#[tokio::test]
async fn a_fix_asks_for_everything_again() {
    let studio = Studio::new("small").await;
    studio.card("POST", "gates/approve", json!({ "gate": "plan" })).await;
    studio.card("POST", "review/checks", json!({})).await;
    let findings = "```code-findings\n{\"findings\":[\
        {\"severity\":\"major\",\"title\":\"No limit\"},{\"severity\":\"minor\",\"title\":\"Slow\",\
        \"suggestion\":\"Ask once\"}]}\n```";
    studio.run("review", findings).await;
    assert_eq!(studio.next().await, json!({ "kind": "trigger_auto_fix" }));

    studio.answer("Fixed.");
    let picked = json!({ "finding_ids": ["review-2"] });
    let (status, said) = studio.card("POST", "review/auto-fix", picked).await;
    assert_eq!(status, StatusCode::OK, "{said}");
    let asked = studio.idle().await;
    assert!(asked.contains("Slow") && asked.contains("Ask once") && !asked.contains("No limit"));
    let (_, report) = studio.card("GET", "review", Value::Null).await;
    assert_eq!(
        (&report["tests_collected"], &report["code_reviewed"]),
        (&json!(false), &json!(false))
    );
    assert_eq!(report["auto_fix"]["iteration"], 0, "a person asked for it");
    assert_eq!(studio.next().await, json!({ "kind": "test_run" }));

    studio.card("POST", "review/checks", json!({})).await;
    let again = json!({ "kind": "run_stage", "stage": "review" });
    assert_eq!(studio.next().await, again, "only another review tells what is left");
    studio.run("review", "```code-findings\n{\"findings\":[]}\n```").await;
    assert_eq!(studio.next().await, json!({ "kind": "await_human_gate", "gate": "verdict" }));
}

#[tokio::test]
async fn a_review_that_does_not_tell_its_findings_is_still_to_do() {
    let studio = Studio::new("small").await;
    studio.card("POST", "gates/approve", json!({ "gate": "plan" })).await;
    studio.card("POST", "review/checks", json!({})).await;
    studio.run("review", "It looks good.").await;
    let (_, report) = studio.card("GET", "review", Value::Null).await;
    assert_eq!(report["code_reviewed"], false);
    assert_eq!(report["code_review_summary"], "It looks good.");
    assert_eq!(studio.next().await, json!({ "kind": "run_stage", "stage": "review" }));
}

/// `tasks.md` as an agent gives it, with these tasks done.
fn four_tasks(done: &[usize]) -> String {
    let lines = [(1, " "), (2, " [P] "), (3, " [P] "), (4, " ")].map(|(own, mark)| {
        let ticked = if done.contains(&own) { "x" } else { " " };
        format!("- [{ticked}] T00{own}{mark}Write part {own} in src/{own}.ts\n")
    });
    format!("```code-artifact:tasks.md\n## Phase 1: Parts\n{}```", lines.concat())
}

/// A card with four tasks, in the implementation.
async fn with_four_tasks() -> Studio {
    let studio = Studio::new("small").await;
    studio.run("specify", "```code-artifact:spec.md\n- **FR-001**: Up to 15%\n```").await;
    studio.card("POST", "gates/approve", json!({ "gate": "spec" })).await;
    studio.run("tasks", &four_tasks(&[])).await;
    studio.card("POST", "gates/approve", json!({ "gate": "prompts" })).await;
    studio
}

impl Studio {
    /// Begins the tasks one by one, with one answer for each run, and waits for the last of them.
    async fn one_by_one(&self, answers: &[String]) -> Vec<String> {
        for (turn, answer) in answers.iter().enumerate() {
            let file = self.dir.path().join(format!("answer{}", turn + 1));
            std::fs::write(file, answer).expect("answer");
        }
        let body = json!({ "provider_slug": "mock", "stage": "implement", "each_task": true });
        let (status, said) = self.card("POST", "runs", body).await;
        assert_eq!(status, StatusCode::OK, "{said}");
        let asked = |turn: usize| {
            std::fs::read_to_string(self.dir.path().join(format!("asked{turn}"))).ok()
        };
        for _ in 0..200 {
            if asked(answers.len()).is_some() {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        self.idle().await;
        // Another one would begin about now.
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        (1..=answers.len()).filter_map(asked).collect()
    }
}

#[tokio::test]
async fn each_task_has_a_run_of_its_own_and_the_next_one_waits_for_it() {
    let studio = with_four_tasks().await;
    let answers = [&[1][..], &[1, 2, 3], &[1, 2, 3, 4]].map(four_tasks);
    let asked = studio.one_by_one(&answers).await;
    let named = |own: &String| {
        let own = own.split("## Instructions").nth(1).expect("instructions");
        (1..=4).filter(|task| own.contains(&format!("- T00{task}: "))).collect::<Vec<_>>()
    };
    assert_eq!(asked.iter().map(named).collect::<Vec<_>>(), [vec![1], vec![2, 3], vec![4]]);
    assert!(asked[1].contains("at the same time") && !asked[2].contains("at the same time"));
    let (_, tasks) = studio.card("GET", "tasks", Value::Null).await;
    assert!(tasks.as_array().expect("tasks").iter().all(|own| own["checked"] == true));
}

#[tokio::test]
async fn a_task_that_is_not_done_holds_the_ones_after_it() {
    let studio = with_four_tasks().await;
    let answers = [four_tasks(&[1]), four_tasks(&[1, 2]), four_tasks(&[1, 2, 3, 4])];
    assert_eq!(studio.one_by_one(&answers).await.len(), 2);
}
