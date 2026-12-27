use std::path::Path;
use std::process::Command;

use rusqlite::Connection;

use super::{adopt_config_dir, adopt_project_dir};
use crate::shared::database::Database;

fn write(path: &Path, body: &str) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    std::fs::write(path, body).expect("write");
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).expect("read")
}

fn git(dir: &Path, args: &[&str]) -> String {
    let identity = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let output =
        Command::new("git").args(identity).args(args).current_dir(dir).output().expect("git");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[tokio::test]
async fn the_configuration_is_copied_once_and_the_previous_one_stays() {
    let dir = tempfile::tempdir().expect("temp");
    let (previous, current) = (dir.path().join("orch-studio"), dir.path().join("code-studio"));
    write(&previous.join("settings.json"), "{}");
    write(&previous.join("skills/a/SKILL.md"), "skill");
    write(&previous.join("locks/board.lock"), "");
    // This connection stays open, so the row is still outside the main file.
    let old = Connection::open(previous.join("orch.db")).expect("old");
    old.execute_batch("PRAGMA journal_mode = WAL; PRAGMA user_version = 1; CREATE TABLE t (x);")
        .and_then(|()| old.execute_batch("INSERT INTO t VALUES (7);"))
        .expect("row");

    adopt_config_dir(&current).await.expect("adopt");

    assert_eq!(read(&current.join("skills/a/SKILL.md")), "skill");
    assert!(!current.join("locks").exists() && !current.join("orch.db").exists());
    let new = Connection::open(Database::in_dir(&current).path()).expect("new");
    let row = |sql: &str| new.query_row(sql, [], |row| row.get::<_, i64>(0)).expect("value");
    assert_eq!((row("SELECT x FROM t"), row("PRAGMA user_version")), (7, 1));
    let mode: String = new.query_row("PRAGMA journal_mode", [], |row| row.get(0)).expect("mode");
    assert_eq!(mode, "wal");
    assert!(previous.join("settings.json").is_file() && previous.join("orch.db").is_file());

    write(&current.join("settings.json"), "mine");
    adopt_config_dir(&current).await.expect("again");
    assert_eq!(read(&current.join("settings.json")), "mine");
    assert_eq!(std::fs::read_dir(dir.path()).expect("list").count(), 2);
}

#[test]
fn a_project_folder_is_renamed_with_what_points_to_it() {
    let dir = tempfile::tempdir().expect("temp");
    let root = dir.path();
    write(&root.join(".gitignore"), ".orch-v3/worktrees/\n");
    git(root, &["init", "-q", "-b", "main"]);
    write(&root.join(".orch-v3/board.json"), r#"{"spec_dir":".orch-v3/specs/c1"}"#);
    write(&root.join(".orch-v3/specs/c1/plan.md"), "See `.orch-v3/specs/c1/spec.md`.");
    write(&root.join(".orch-v3/rag/manifest.json"), "{}");
    git(root, &["add", "."]);
    git(root, &["commit", "-qm", "init"]);
    git(root, &["worktree", "add", "-q", "-b", "c1", ".orch-v3/worktrees/c1"]);
    let hook =
        r#"{"hooks":[{"tag":"orch-studio-v3:hooks","command":"orch flow check --project p"}]}"#;
    write(&root.join(".claude/settings.json"), hook);
    write(&root.join(".claude/rules/orch-studio.md"), "<!-- orch-studio-v3:rules:begin -->");
    write(&root.join(".gemini/orch-studio.md"), "written by a person");
    write(&root.join("src/notes.md"), "about .orch-v3");

    assert!(adopt_project_dir(root).expect("adopt"));

    assert!(!root.join(".orch-v3").exists());
    assert_eq!(read(&root.join(".code/board.json")), r#"{"spec_dir":".code/specs/c1"}"#);
    assert_eq!(read(&root.join(".code/specs/c1/plan.md")), "See `.code/specs/c1/spec.md`.");
    assert_eq!(read(&root.join(".gitignore")), ".code/worktrees/\n");
    assert!(!root.join(".code/rag/manifest.json").exists());
    let settings = read(&root.join(".claude/settings.json"));
    assert!(settings.contains("code-studio:hooks") && settings.contains("cs flow check"));
    assert!(root.join(".claude/rules/code-studio.md").is_file());
    // What the app did not write keeps its name and its text.
    assert_eq!(read(&root.join(".gemini/orch-studio.md")), "written by a person");
    assert_eq!(read(&root.join("src/notes.md")), "about .orch-v3");
    // Git finds the worktree in its new place, and the work of its branch was not touched.
    let worktree = root.join(".code/worktrees/c1");
    assert_eq!(git(&worktree, &["status", "--porcelain"]), "");
    assert!(git(root, &["worktree", "list"]).contains(".code/worktrees/c1"));

    assert!(!adopt_project_dir(root).expect("again"));
}

#[test]
fn a_folder_that_already_exists_is_never_mixed() {
    let dir = tempfile::tempdir().expect("temp");
    write(&dir.path().join(".orch-v3/board.json"), "old");
    write(&dir.path().join(".code/board.json"), "new");
    assert!(!adopt_project_dir(dir.path()).expect("adopt"));
    assert_eq!(read(&dir.path().join(".orch-v3/board.json")), "old");
    assert_eq!(read(&dir.path().join(".code/board.json")), "new");
}
