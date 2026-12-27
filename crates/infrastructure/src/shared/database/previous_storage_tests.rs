use std::path::Path;

use rusqlite::Connection;
use serde_json::{Value, json};

use super::super::{Database, Records};
use super::import_previous_storage;

fn write(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    std::fs::write(path, body).expect("write");
}

fn one(database: &Database, sql: &str) -> String {
    database.open().expect("open").query_row(sql, [], |row| row.get(0)).expect(sql)
}

#[tokio::test]
async fn earlier_files_come_in_once_and_stay_as_they_were() {
    let dir = tempfile::tempdir().expect("temp");
    let (config, home) = (dir.path().join("config"), dir.path().join("home"));
    let project = dir.path().join("project");
    let unplugged = dir.path().join("unplugged");
    let projects = json!({ "projects": [
        { "id": "demo", "display_name": "Demo", "path": project },
        { "id": "usb", "display_name": "Usb", "path": unplugged },
    ]});
    write(&config.join("projects.json"), &projects.to_string());
    write(&config.join("mcp_checks.json"), r#"{"global/a":{"checked":1}}"#);
    write(&home.join("mcp.json"), r#"{"servers":[]}"#);
    write(&home.join("attention_acks.json"), r#"{"acknowledged_at_unix_ms":{"x":7}}"#);
    write(&home.join("devices.json"), "{ cut");
    let old = project.join(".orch-v3");
    write(&old.join("sessions/s1.json"), r#"{"id":"s1","project_id":"demo"}"#);
    write(&old.join("sessions/s2.json"), r#"{"id":"s2","project_id":"other"}"#);
    write(&old.join("quality/metrics.jsonl"), "{\"id\":\"m1\"}\nBROKEN\n{\"id\":\"m2\"}\n");
    Connection::open(config.join("automations.db"))
        .and_then(|old| {
            old.execute_batch(
                "CREATE TABLE event_triggers (id TEXT, project_id TEXT, name TEXT, event_kind TEXT,
                     stage_filter TEXT, action_kind TEXT, action_payload TEXT, enabled INTEGER,
                     created_at_unix_ms INTEGER, updated_at_unix_ms INTEGER, gone TEXT);
                 INSERT INTO event_triggers VALUES
                     ('t', NULL, 'T', 'card_moved', 'refinement', 'notify', NULL, 1, 0, 0, 'x');",
            )
        })
        .expect("old automations");
    Connection::open(config.join("vault_metadata.db"))
        .and_then(|old| {
            old.execute_batch(
                "CREATE TABLE vault_secret_metadata (scope_kind TEXT, project_id TEXT,
                     secret_key TEXT, label TEXT, description TEXT, allowed_slugs_json TEXT,
                     created_at_unix_ms INTEGER, updated_at_unix_ms INTEGER);
                 INSERT INTO vault_secret_metadata VALUES
                     ('global', NULL, 'KEY', 'Key', NULL, '[]', 1, 1);",
            )
        })
        .expect("old vault");
    write(&config.join("journal.db"), "not a database");

    let database = Database::in_dir(&config);
    for _ in 0..2 {
        import_previous_storage(&database, &config, Some(home.clone())).await.expect("import");
    }

    let count = |kind| {
        one(&database, &format!("SELECT CAST(COUNT(*) AS TEXT) FROM records WHERE kind = '{kind}'"))
    };
    let kinds = ["project", "mcp_check", "attention_ack", "agent_session", "session_metric"];
    assert_eq!(kinds.map(count), ["2", "1", "1", "1", "2"]);
    let trigger = "SELECT event_kind || ':' || stage_filter FROM event_triggers";
    assert_eq!(one(&database, trigger), "card_stage_changed:specify");
    let secret = "SELECT secret_key || project_id FROM vault_secret_metadata";
    assert_eq!(one(&database, secret), "KEY");
    assert!(config.join("mcp.json").is_file());
    assert!(!old.exists() && project.join(".code/sessions/s1.json").is_file());
    assert!(home.join("mcp.json").is_file());

    // What was deleted afterwards does not come back, and a disk that returns is read.
    let sessions: Records<Value> = Records::new(database.clone(), "agent_session");
    assert!(sessions.delete("demo", "s1").await.expect("delete"));
    write(
        &unplugged.join(".orch-v3/flow/worktrees/c1.json"),
        r#"{"card_id":"c1","path":".orch-v3/worktrees/c1"}"#,
    );
    import_previous_storage(&database, &config, Some(home)).await.expect("import");
    assert!(sessions.all("demo").await.expect("all").is_empty());
    let worktrees: Records<Value> = Records::new(database, "worktree");
    let returned = worktrees.all("usb").await.expect("all");
    assert_eq!(returned.len(), 1);
    assert_eq!(returned[0]["path"], ".code/worktrees/c1");
}
