use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use application::agent::ports::InstalledAgentsStore;
use application::shared::ports::{Clock, PortError};
use application::usage::ports::{AccountReadingState, LedgerEntry, UsageLedger, WorkFolder};
use async_trait::async_trait;
use domain::{
    AgentCapabilities, AgentCapabilityProfile, AgentKind, AgentKindSlug, CapabilitySource,
    DetectedAgent, InstalledAgentsSnapshot,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::{AccountHistory, CliLogin, ConversationFolders, GrokBuildAccount};
use crate::shared::database::Database;
use crate::system::SystemClock;
use crate::usage::SqliteUsageLedger;

const RENEWED: &str = "renewed";

struct Installed(DetectedAgent);

#[async_trait]
impl InstalledAgentsStore for Installed {
    async fn list_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        Ok(InstalledAgentsSnapshot::new(String::new(), vec![self.0.clone()]))
    }
    async fn rescan_installed(&self) -> Result<InstalledAgentsSnapshot, PortError> {
        self.list_installed().await
    }
}

/// What the account has. Only the renewed login opens it.
#[derive(Default)]
struct Told {
    person: u64,
    alone: Vec<Value>,
    in_team: Vec<Value>,
    asked: Vec<(String, Value)>,
}

fn answer(told: &mut Told, question: &str, body: &Value) -> Value {
    told.asked.push((question.to_owned(), body.clone()));
    match question {
        "GetMe" => json!({ "userId": told.person }),
        "GetTeams" => json!({ "teams": [{ "id": 7 }] }),
        _ => {
            let every = if body["teamId"] == 7 { &told.in_team } else { &told.alone };
            let place = usize::try_from(body["page"].as_u64().expect("page") - 1).expect("page");
            let page: Vec<_> = every.iter().skip(place * 1_000).take(1_000).collect();
            json!({ "totalUsageEventsCount": every.len(), "usageEventsDisplay": page })
        }
    }
}

async fn serve(told: Arc<Mutex<Told>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let place = format!("http://{}", listener.local_addr().expect("address"));
    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut read = Vec::new();
            let (head, body) = loop {
                let mut piece = [0; 4_096];
                let count = socket.read(&mut piece).await.expect("read");
                read.extend(&piece[..count]);
                let text = String::from_utf8_lossy(&read).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n")
                    && let Ok(body) = serde_json::from_str::<Value>(body)
                {
                    break (head.to_owned(), body);
                }
            };
            let question = head.split([' ', '/']).nth(3).expect("question").to_owned();
            let (status, body) = if head.contains(&format!("Bearer {RENEWED}")) {
                ("200 OK", answer(&mut told.lock().expect("told"), &question, &body))
            } else {
                ("401 Unauthorized", json!({}))
            };
            let body = body.to_string();
            let reply = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            socket.write_all(reply.as_bytes()).await.expect("write");
        }
    });
    place
}

struct World {
    dir: tempfile::TempDir,
    told: Arc<Mutex<Told>>,
    database: Database,
    history: AccountHistory,
    now: u64,
}

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    std::fs::write(path, text).expect("file");
}

/// The program writes the renewed login when it is asked who is there.
async fn world(renews: bool) -> World {
    let dir = tempfile::tempdir().expect("temp");
    let login = dir.path().join("auth.json");
    write(&login, r#"{"accessToken":"old"}"#);
    let program = dir.path().join("cursor-agent");
    let text = format!(r#"{{"accessToken":"{RENEWED}"}}"#);
    let renew = if renews { format!("echo '{text}' > {}", login.display()) } else { String::new() };
    write(&program, &format!("#!/bin/sh\n[ \"$1\" = status ] || exit 1\n{renew}\n"));
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).expect("mode");

    let slug = AgentKindSlug::new("cursor_cli").expect("slug");
    let kind = AgentKind::new(slug, "Grok Build", 1).expect("kind");
    let declared = CapabilitySource::DeclaredFallback;
    let profile = AgentCapabilityProfile::new(AgentCapabilities::HEADLESS, declared, None);
    let agent = DetectedAgent::new(kind, true, Some(program.display().to_string()), None, profile);

    let told = Arc::new(Mutex::new(Told { person: 1, ..Told::default() }));
    let place = serve(Arc::clone(&told)).await;
    let account = GrokBuildAccount::at(&place, CliLogin::File(login), Arc::new(Installed(agent)));
    let projects = dir.path().join("projects");
    std::fs::create_dir_all(projects.join("code-shop/agent-transcripts/talk")).expect("talk");
    std::fs::create_dir_all(projects.join("1773865075536/agent-transcripts/loose")).expect("loose");
    let database = Database::in_dir(&dir.path().join("db"));
    let folders = ConversationFolders(vec![projects]);
    let clock = Arc::new(SystemClock);
    let now = clock.unix_millis();
    let history = AccountHistory::new(database.clone(), account.expect("account"), folders, clock);
    World { dir, told, database, history, now }
}

impl World {
    async fn state(&self) -> AccountReadingState {
        self.history.status().await.expect("status").expect("installed").state
    }

    async fn entries(&self) -> Vec<LedgerEntry> {
        SqliteUsageLedger::new(self.database.clone()).since(0).await.expect("since")
    }
}

fn event(name: &str, at: u64, conversation: &str, by_program: bool) -> Value {
    json!({
        "usageEventId": name, "timestamp": at.to_string(), "model": "grok-4",
        "conversationId": conversation, "isHeadless": by_program, "clientType": "cli",
        "tokenUsage": { "inputTokens": 100, "cacheReadTokens": 50, "outputTokens": 10,
            "totalCents": 25 },
    })
}

#[tokio::test]
async fn what_the_account_counted_comes_with_the_login_of_the_cli() {
    let world = world(true).await;
    let at = world.now - 60_000;
    world.told.lock().expect("told").alone = vec![
        event("a", at, "talk", false),
        event("a", at, "talk", false),
        event("b", at, "loose", false),
        json!({ "timestamp": at.to_string(), "model": "grok-4" }),
    ];
    world.told.lock().expect("told").in_team = vec![event("c", at - 1, "talk", false)];
    world.history.read(false).await;

    assert_eq!(world.state().await, AccountReadingState::Read);
    let entries = world.entries().await;
    assert_eq!(entries.len(), 3);
    let folder = Some(WorkFolder::Flattened("code-shop".to_owned()));
    assert_eq!(entries.iter().filter(|own| own.folder == folder).count(), 2);
    assert_eq!(entries[0].record.told_cost_usd, Some(0.25));
    assert_eq!(entries[0].record.tokens.expect("tokens").total(), 160);
    let asked = world.told.lock().expect("told").asked.clone();
    assert_eq!(asked.last().map(|(_, body)| body["userId"].clone()), Some(json!(1)));

    // Another one right after does not ask again, and one that must be fresh does not count twice.
    world.history.read(false).await;
    assert_eq!(world.told.lock().expect("told").asked.len(), asked.len());
    world.history.read(true).await;
    assert_eq!(world.entries().await.len(), 3);

    // Another account takes the place of everything.
    *world.told.lock().expect("told") = Told { person: 2, ..Told::default() };
    world.history.read(true).await;
    assert!(world.entries().await.is_empty());
    drop(world.dir);
}

#[tokio::test]
async fn only_what_the_cli_asked_counts() {
    let world = world(true).await;
    let with = |name: &str, field: &str, value: Value| {
        let mut own = event(name, world.now - 5, "talk", false);
        own[field] = value;
        own
    };
    let untold = |name: &str, field: &str, value: &str| {
        let mut own = with(name, field, json!(value));
        own["clientType"] = Value::Null;
        own
    };
    world.told.lock().expect("told").alone = vec![
        with("cli", "model", json!("told")),
        with("editor", "clientType", json!("ide")),
        with("bot", "clientType", json!("grok-bot-desktop")),
        with("cloud", "clientType", json!("cloud-agent")),
        untold("old", "model", "untold"),
        untold("old-bot", "model", "grok-bot-default"),
        untold("old-automation", "automationId", "one"),
        untold("old-cloud", "cloudAgentId", "one"),
    ];
    world.history.read(false).await;
    let entries = world.entries().await;
    let mut models: Vec<_> = entries.iter().map(|own| own.record.model.as_deref()).collect();
    models.sort_unstable();
    assert_eq!(models, [Some("told"), Some("untold")]);
}

#[tokio::test]
async fn every_page_is_read() {
    let world = world(true).await;
    let events = (0..1_001).map(|own| event(&own.to_string(), world.now - 5, "talk", false));
    world.told.lock().expect("told").alone = events.collect();
    world.history.read(false).await;
    assert_eq!(world.entries().await.len(), 1_001);
}

#[tokio::test]
async fn a_login_that_nobody_renews_is_told_and_what_was_read_stays() {
    let world = world(false).await;
    world.history.read(false).await;
    assert_eq!(world.state().await, AccountReadingState::SignedOut);
    assert!(world.told.lock().expect("told").asked.is_empty());
}

#[tokio::test]
async fn a_run_of_the_app_counts_once_with_the_cost_of_the_account() {
    let world = world(true).await;
    let (began, ended) = (world.now - 60_000, world.now - 30_000);
    world.told.lock().expect("told").alone = vec![
        event("in", began + 10_000, "talk", true),
        event("by-hand", began + 10_000, "talk", false),
        event("later", ended + 20_000, "talk", true),
    ];
    let conn = world.database.open().expect("open");
    let summary = json!({
        "id": "run", "provider": "cursor_cli", "status": "completed", "model": "grok-4",
        "finished_at": ended,
        "usage": { "input_tokens": 100, "output_tokens": 10, "cost_usd": null, "is_final": true },
    });
    conn.execute(
        "INSERT INTO agent_runs (id, project_id, owner, started_at_unix_ms, summary, body)
         VALUES ('run', 'demo', 'card:c', ?1, ?2, '{}')",
        rusqlite::params![began, summary.to_string()],
    )
    .expect("run");
    world.history.read(false).await;
    let entries = world.entries().await;
    assert_eq!(entries.len(), 3);
    let run = entries.iter().find(|own| own.record.project_id.is_some()).expect("run");
    assert_eq!(run.record.told_cost_usd, Some(0.25));
}
