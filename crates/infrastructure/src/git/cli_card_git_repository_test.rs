use std::path::Path;
use std::process::Command as StdCommand;

use application::card_git::ports::CardGitRepository;
use domain::{CardGitArea, CommitMessage};

use super::CliCardGitRepository;

fn git(folder: &Path, args: &[&str]) -> String {
    let own = ["-c", "user.name=a", "-c", "user.email=a@b", "-c", "commit.gpgsign=false"];
    let done =
        StdCommand::new("git").args(own).args(args).current_dir(folder).output().expect("git");
    assert!(done.status.success(), "{args:?}: {}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

fn init_repo(folder: &Path) {
    git(folder, &["init", "-q", "-b", "main"]);
    std::fs::write(folder.join("readme.md"), "hello\n").expect("write");
    git(folder, &["add", "."]);
    git(folder, &["commit", "-q", "-m", "init"]);
    git(folder, &["config", "user.name", "a"]);
    git(folder, &["config", "user.email", "a@b"]);
}

#[tokio::test]
async fn stages_commits_and_reports_ahead_of_base() {
    let dir = tempfile::tempdir().expect("temp");
    init_repo(dir.path());
    git(dir.path(), &["checkout", "-q", "-b", "card/de-1-filter"]);
    std::fs::write(dir.path().join("retry.java"), "class Retry {}\n").expect("write");

    let repo = CliCardGitRepository;
    let worktree = dir.path().to_string_lossy();
    let before = repo.snapshot(&worktree, "main").await.expect("status");
    assert!(before.files.iter().any(|file| file.area() == CardGitArea::Untracked));

    repo.stage(&worktree, &["retry.java".to_owned()]).await.expect("stage");
    let staged = repo.snapshot(&worktree, "main").await.expect("staged");
    assert!(staged.files.iter().any(|file| file.area() == CardGitArea::Staged));

    let message = CommitMessage::new("add retry").expect("message");
    repo.commit(&worktree, &message).await.expect("commit");
    let after = repo.snapshot(&worktree, "main").await.expect("after");
    assert_eq!(after.ahead, 1);
    assert!(after.files.is_empty());
    assert_eq!(after.commits.len(), 1);
}

#[tokio::test]
async fn discard_needs_the_working_tree_and_push_reaches_a_bare_remote() {
    let dir = tempfile::tempdir().expect("temp");
    let remote = tempfile::tempdir().expect("remote");
    init_repo(dir.path());
    git(remote.path(), &["init", "-q", "--bare"]);
    git(dir.path(), &["remote", "add", "origin", remote.path().to_str().expect("remote")]);
    git(dir.path(), &["checkout", "-q", "-b", "card/de-1-filter"]);
    std::fs::write(dir.path().join("readme.md"), "changed\n").expect("write");

    let repo = CliCardGitRepository;
    let worktree = dir.path().to_string_lossy();
    repo.discard(&worktree, &["readme.md".to_owned()]).await.expect("discard");
    let clean = repo.snapshot(&worktree, "main").await.expect("clean");
    assert!(clean.files.is_empty());

    std::fs::write(dir.path().join("notes.md"), "n\n").expect("write");
    repo.stage(&worktree, &[]).await.expect("stage all");
    repo.commit(&worktree, &CommitMessage::new("notes").expect("msg")).await.expect("commit");
    repo.push(&worktree, "origin", false).await.expect("push");
    let pushed = git(remote.path(), &["rev-parse", "card/de-1-filter"]);
    assert!(!pushed.is_empty());
}

#[tokio::test]
async fn diff_renders_old_and_new_contents() {
    let dir = tempfile::tempdir().expect("temp");
    init_repo(dir.path());
    std::fs::write(dir.path().join("readme.md"), "changed\n").expect("write");
    let repo = CliCardGitRepository;
    let diff = repo.diff(&dir.path().to_string_lossy(), "readme.md").await.expect("diff");
    assert!(diff.old_contents().contains("hello"));
    assert!(diff.new_contents().contains("changed"));
    assert!(diff.patch().contains("changed") || diff.patch().contains("hello"));
}
