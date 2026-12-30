//! [`CliSessionCopies`].

use std::path::{Path, PathBuf};

use application::agent_session::ports::{CopyMerge, SessionCopies, SessionCopyChanges};
use application::shared::ports::PortError;
use async_trait::async_trait;
use domain::{AgentSessionId, FileChange, FileChangeKind, MergeWork, ProjectPath, SessionCopy};
use tokio::io::AsyncWriteExt;
use tokio::process::Command;
use tracing::warn;

use super::cli_session_git_snapshot::CliSessionGitSnapshot;
use super::copy_merge::CopyMerging;
use crate::agent::output::diff::unified;
use crate::worktree::{WORKTREES, hide_worktrees, mark_new_copy};

/// Options that a person may have changed, and that change what a diff looks like.
const PLAIN_DIFF: [&str; 7] = [
    "-c",
    "core.quotePath=false",
    "diff",
    "--no-color",
    "--no-ext-diff",
    "--no-renames",
    "--src-prefix=a/",
];

/// Copies as worktrees of git, each with a branch of its own.
#[derive(Debug, Default, Clone, Copy)]
pub struct CliSessionCopies;

async fn git(folder: &Path, args: &[&str]) -> Result<Vec<u8>, PortError> {
    let output = Command::new("git").args(args).current_dir(folder).output().await;
    let output = output.map_err(|e| PortError::Git(format!("spawn git: {e}")))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(PortError::Git(String::from_utf8_lossy(&output.stderr).trim().to_owned()))
}

pub(super) async fn git_line(folder: &Path, args: &[&str]) -> Result<String, PortError> {
    Ok(String::from_utf8_lossy(&git(folder, args).await?).trim().to_owned())
}

/// What changed since the copy was made, committed or not.
async fn diff(folder: &Path, copy: &SessionCopy, extra: &[&str]) -> Result<Vec<u8>, PortError> {
    let now = CliSessionGitSnapshot::capture_working_tree_sha(folder).await?;
    let now = now.ok_or_else(|| PortError::Git("the folder has no tree".to_owned()))?;
    let args = [&PLAIN_DIFF[..], &["--dst-prefix=b/"], extra, &[&copy.base_sha, &now]].concat();
    git(folder, &args).await
}

pub(super) fn folder_of(project: &ProjectPath, copy: &SessionCopy) -> Result<PathBuf, PortError> {
    let folder = Path::new(project.as_str()).join(&copy.folder);
    if folder.is_dir() { Ok(folder) } else { Err(PortError::missing("session.copy_not_found", "")) }
}

#[async_trait]
impl SessionCopies for CliSessionCopies {
    async fn has_commit(&self, project: &ProjectPath) -> Result<bool, PortError> {
        let root = Path::new(project.as_str());
        let inside = git_line(root, &["rev-parse", "--show-prefix"]).await;
        let base = git_line(root, &["rev-parse", "--verify", "HEAD^{commit}"]).await;
        Ok(inside.is_ok() && base.is_ok())
    }

    async fn create(
        &self,
        project: &ProjectPath,
        id: &AgentSessionId,
        title: &str,
    ) -> Result<SessionCopy, PortError> {
        let root = Path::new(project.as_str());
        // A project may be a folder inside of its repository.
        let inside = git_line(root, &["rev-parse", "--show-prefix"]).await;
        let base = git_line(root, &["rev-parse", "--verify", "HEAD^{commit}"]).await;
        let (Ok(inside), Ok(base_sha)) = (inside, base) else {
            return Err(PortError::invalid("session.copy_needs_commit", ""));
        };
        hide_worktrees(root).await?;
        let place = format!("{WORKTREES}/conversation-{}", id.as_str());
        let branch = SessionCopy::branch_name(title, id);
        git(root, &["worktree", "add", "-b", &branch, &place, &base_sha]).await?;
        mark_new_copy(&root.join(&place)).await?;
        let folder = Path::new(&place).join(&inside).to_string_lossy().into_owned();
        // The folder of the project may be new, and then its last commit does not have it.
        let made = tokio::fs::create_dir_all(root.join(&folder)).await;
        made.map_err(|e| PortError::Io(format!("make {folder}: {e}")))?;
        Ok(SessionCopy { folder: folder.trim_end_matches('/').to_owned(), branch, base_sha })
    }

    async fn changes(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
    ) -> Result<SessionCopyChanges, PortError> {
        let folder = folder_of(project, copy)?;
        let text = diff(&folder, copy, &[]).await?;
        let since = format!("{}..HEAD", copy.base_sha);
        let commits = git_line(&folder, &["rev-list", "--count", &since]).await?;
        Ok(SessionCopyChanges {
            files: changed_files(&String::from_utf8_lossy(&text)),
            commits: commits.parse().unwrap_or_default(),
        })
    }

    async fn merge(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
    ) -> Result<CopyMerge, PortError> {
        let root = top_folder(project).await?;
        let conflicts = merging(&root, project, copy).await?.conflicts();
        let mut alone = self.changes(project, copy).await?.files;
        alone.retain(|own| conflicts.iter().all(|other| other.path != own.path));
        Ok(CopyMerge { alone, conflicts })
    }

    async fn bring(
        &self,
        project: &ProjectPath,
        copy: &SessionCopy,
        work: &MergeWork,
    ) -> Result<(), PortError> {
        let root = top_folder(project).await?;
        let index = CliSessionGitSnapshot::temp_index_path();
        let patch = merging(&root, project, copy).await?.patch(work, &index).await;
        let _ = tokio::fs::remove_file(&index).await;
        let patch = patch?;
        if patch.is_empty() {
            return Ok(());
        }
        // Without `--reject` git writes every file or none.
        let mut apply = Command::new("git")
            .args(["apply", "--whitespace=nowarn", "-"])
            .current_dir(root)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| PortError::Git(format!("spawn git: {e}")))?;
        if let Some(mut input) = apply.stdin.take() {
            // When git gives up early, its error says more than the closed pipe.
            let _ = input.write_all(&patch).await;
        }
        let output = apply.wait_with_output().await;
        let output = output.map_err(|e| PortError::Git(format!("git apply: {e}")))?;
        if output.status.success() {
            return Ok(());
        }
        let error = String::from_utf8_lossy(&output.stderr);
        warn!(%error, "the changes of a conversation do not fit in the project");
        Err(PortError::Refused { code: "session.copy_conflict", subject: conflicting(&error) })
    }

    async fn discard(&self, project: &ProjectPath, copy: &SessionCopy) -> Result<(), PortError> {
        let root = Path::new(project.as_str());
        if let Ok(folder) = folder_of(project, copy) {
            let top = git_line(&folder, &["rev-parse", "--show-toplevel"]).await?;
            git(root, &["worktree", "remove", "--force", &top]).await?;
        }
        git(root, &["worktree", "prune"]).await?;
        let branch = format!("refs/heads/{}", copy.branch);
        if git(root, &["rev-parse", "--verify", "--quiet", &branch]).await.is_ok() {
            git(root, &["branch", "-D", &copy.branch]).await?;
        }
        Ok(())
    }
}

/// Top folder of the repository: a project may be a folder inside of it.
async fn top_folder(project: &ProjectPath) -> Result<PathBuf, PortError> {
    let top = git_line(Path::new(project.as_str()), &["rev-parse", "--show-toplevel"]).await?;
    Ok(PathBuf::from(top))
}

/// The project as it is now with the work of the copy.
async fn merging<'a>(
    root: &'a Path,
    project: &ProjectPath,
    copy: &SessionCopy,
) -> Result<CopyMerging<'a>, PortError> {
    let no_tree = || PortError::Git("the folder has no tree".to_owned());
    let folder = folder_of(project, copy)?;
    let theirs = CliSessionGitSnapshot::capture_working_tree_sha(&folder).await?;
    let ours = CliSessionGitSnapshot::capture_working_tree_sha(root).await?;
    let (ours, theirs) = (ours.ok_or_else(no_tree)?, theirs.ok_or_else(no_tree)?);
    CopyMerging::of(root, &copy.base_sha, ours, &theirs).await
}

/// The first file that git could not change, from `error: patch failed: src/a.rs:3`.
fn conflicting(error: &str) -> String {
    let line = error.lines().find_map(|line| line.strip_prefix("error: ")).unwrap_or_default();
    let name = line.strip_prefix("patch failed: ").unwrap_or(line);
    name.split(':').next().unwrap_or_default().trim().to_owned()
}

/// Files of a diff with many of them.
fn changed_files(diff: &str) -> Vec<FileChange> {
    let starts = diff.match_indices("diff --git ").map(|(at, _)| at);
    let starts: Vec<usize> =
        starts.filter(|at| *at == 0 || diff.as_bytes()[at - 1] == b'\n').collect();
    let ends = starts.iter().skip(1).copied().chain([diff.len()]);
    starts.iter().zip(ends).filter_map(|(start, end)| changed_file(&diff[*start..end])).collect()
}

fn changed_file(diff: &str) -> Option<FileChange> {
    let mut lines = diff.lines();
    // `a/NAME b/NAME`, the same name twice: renames are told as a new and a deleted file.
    let names = lines.next()?.strip_prefix("diff --git a/")?;
    let path = names.get(..names.len().checked_sub(3)? / 2)?.to_owned();
    let headers = lines.take_while(|line| !line.starts_with("@@"));
    let (mut kind, mut binary) = (FileChangeKind::Modified, false);
    for header in headers {
        if header.starts_with("new file") {
            kind = FileChangeKind::Created;
        } else if header.starts_with("deleted file") {
            kind = FileChangeKind::Deleted;
        }
        binary |= header.starts_with("Binary files");
    }
    Some(if binary {
        FileChange::named(path, kind)
    } else {
        FileChange::with_lines(path, kind, unified(diff))
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::TempDir;

    use application::agent_session::ports::MergeWorks as _;
    use domain::{FileConflict, MergeAnswer, MergeChoice, MergeProposal, MergeSide, merged_text};

    use super::super::git_merge_works::GitMergeWorks;
    use super::{
        AgentSessionId, CliSessionCopies, FileChangeKind, MergeWork, ProjectPath, SessionCopies,
        git, git_line,
    };

    async fn repository() -> (TempDir, ProjectPath) {
        let dir = TempDir::new().expect("folder");
        let run = async |args: &[&str]| git(dir.path(), args).await.expect("git");
        run(&["init", "-q", "-b", "main"]).await;
        run(&["config", "user.email", "cs@test"]).await;
        run(&["config", "user.name", "Code Studio"]).await;
        write(dir.path(), "kept.txt", "one\ntwo\nthree\n");
        write(dir.path(), "gone.txt", "bye\n");
        run(&["add", "-A"]).await;
        run(&["commit", "-q", "-m", "init"]).await;
        let path = ProjectPath::new(dir.path().to_str().expect("utf8")).expect("path");
        (dir, path)
    }

    fn write(folder: &Path, name: &str, text: &str) {
        std::fs::write(folder.join(name), text).expect("write");
    }

    fn read(folder: &Path, name: &str) -> String {
        std::fs::read_to_string(folder.join(name)).expect("read")
    }

    fn id() -> AgentSessionId {
        AgentSessionId::new("session-1").expect("id")
    }

    #[tokio::test]
    async fn work_in_a_copy_comes_to_the_project_without_a_commit() {
        let (dir, project) = repository().await;
        let copy = CliSessionCopies.create(&project, &id(), "Dates now").await.expect("copy");
        assert_eq!(copy.branch, "chat/dates-now-ssion1");
        let folder = dir.path().join(&copy.folder);
        write(&folder, "kept.txt", "one\n2\nthree\n");
        write(&folder, "new é.txt", "hi\n");
        std::fs::write(folder.join("image.bin"), [0, 159, 146, 150]).expect("binary");
        std::fs::remove_file(folder.join("gone.txt")).expect("remove");
        git(&folder, &["add", "kept.txt"]).await.expect("add");
        git(&folder, &["commit", "-q", "-m", "by the agent"]).await.expect("commit");

        // The project does not see any of it, not even the folder of the copy.
        let status = async || git_line(dir.path(), &["status", "--porcelain"]).await.expect("git");
        assert_eq!(status().await, "");

        let changes = CliSessionCopies.changes(&project, &copy).await.expect("changes");
        assert_eq!(changes.commits, 1);
        let told: Vec<_> =
            changes.files.iter().map(|f| (f.path.as_str(), f.kind, f.added, f.removed)).collect();
        assert_eq!(
            told,
            [
                ("gone.txt", FileChangeKind::Deleted, Some(0), Some(1)),
                ("image.bin", FileChangeKind::Created, None, None),
                ("kept.txt", FileChangeKind::Modified, Some(1), Some(1)),
                ("new é.txt", FileChangeKind::Created, Some(1), Some(0)),
            ]
        );

        write(dir.path(), "mine.txt", "of the person\n");
        CliSessionCopies.bring(&project, &copy, &MergeWork::default()).await.expect("bring");
        CliSessionCopies.discard(&project, &copy).await.expect("discard");
        assert_eq!(read(dir.path(), "kept.txt"), "one\n2\nthree\n");
        assert_eq!(read(dir.path(), "mine.txt"), "of the person\n");
        assert!(dir.path().join("image.bin").exists() && !dir.path().join("gone.txt").exists());
        assert!(!folder.exists());
        assert_eq!(git_line(dir.path(), &["branch", "--list", "chat/*"]).await.expect("git"), "");
        let log = git_line(dir.path(), &["log", "--format=%s"]).await.expect("git");
        assert_eq!(log, "init");
    }

    #[tokio::test]
    async fn changes_that_do_not_fit_leave_the_project_as_it_was() {
        let (dir, project) = repository().await;
        let copy = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        let folder = dir.path().join(&copy.folder);
        write(&folder, "a new one.txt", "hi\n");
        write(&folder, "kept.txt", "one\n2\nthree\n");
        write(dir.path(), "kept.txt", "one\nTWO\nthree\n");
        let error = CliSessionCopies
            .bring(&project, &copy, &MergeWork::default())
            .await
            .expect_err("conflict");
        assert_eq!(error.message(), ("session.copy_conflict", "kept.txt"));
        assert_eq!(read(dir.path(), "kept.txt"), "one\nTWO\nthree\n");
        assert!(!dir.path().join("a new one.txt").exists() && folder.exists());
    }

    #[tokio::test]
    async fn a_project_inside_of_a_repository_keeps_its_place() {
        let (dir, _) = repository().await;
        let app = dir.path().join("apps/web");
        std::fs::create_dir_all(&app).expect("app");
        let project = ProjectPath::new(app.to_str().expect("utf8")).expect("path");
        let copy = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        let folder = app.join(&copy.folder);
        assert!(folder.ends_with("conversation-session-1/apps/web"), "{}", copy.folder);
        write(&folder, "page.txt", "hi\n");
        CliSessionCopies.bring(&project, &copy, &MergeWork::default()).await.expect("bring");
        assert_eq!(read(&app, "page.txt"), "hi\n");

        // Somebody removed the folder by hand.
        std::fs::remove_dir_all(app.join(".code")).expect("remove");
        CliSessionCopies.discard(&project, &copy).await.expect("discard");
        assert_eq!(git_line(dir.path(), &["branch", "--list", "chat/*"]).await.expect("git"), "");
    }

    #[tokio::test]
    async fn a_folder_without_a_commit_cannot_be_copied() {
        let dir = TempDir::new().expect("folder");
        let project = ProjectPath::new(dir.path().to_str().expect("utf8")).expect("path");
        let error = CliSessionCopies.create(&project, &id(), "x").await.expect_err("refused");
        assert_eq!(error.message().0, "session.copy_needs_commit");
    }

    fn kept(id: &str, answer: MergeAnswer) -> (String, MergeChoice) {
        (id.to_owned(), MergeChoice::Own(answer))
    }

    #[tokio::test]
    async fn what_a_person_decided_goes_to_the_project_with_the_rest() {
        let (dir, project) = repository().await;
        let ten = "1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n".to_owned();
        write(dir.path(), "far.txt", &ten);
        write(dir.path(), "image.bin", "a\0a");
        git(dir.path(), &["add", "-A"]).await.expect("add");
        git(dir.path(), &["commit", "-q", "-m", "more"]).await.expect("commit");
        let copy = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        let folder = dir.path().join(&copy.folder);
        // The same file in two far places comes together by itself.
        write(&folder, "far.txt", &ten.replace("9\n", "nine\n"));
        write(dir.path(), "far.txt", &ten.replace("2\n", "two\n"));
        write(&folder, "kept.txt", "one\n2\nthree\n");
        write(dir.path(), "kept.txt", "one\nTWO\nthree\n");
        write(&folder, "image.bin", "a\0copy");
        write(dir.path(), "image.bin", "a\0project");
        std::fs::remove_file(folder.join("gone.txt")).expect("remove");
        write(dir.path(), "gone.txt", "still here\n");

        let merge = async || CliSessionCopies.merge(&project, &copy).await.expect("merge");
        let found = merge().await;
        let alone: Vec<_> = found.alone.iter().map(|own| own.path.as_str()).collect();
        assert_eq!(alone, ["far.txt"]);
        let paths: Vec<_> = found.conflicts.iter().map(|own| own.path.as_str()).collect();
        assert_eq!(paths, ["gone.txt", "image.bin", "kept.txt"]);
        let whole = |at: usize| match &found.conflicts[at].conflict {
            FileConflict::Whole { project, conversation, .. } => (*project, *conversation),
            FileConflict::Lines(_) => panic!("lines"),
        };
        assert_eq!((whole(0), whole(1)), ((Some(11), None), (Some(9), Some(6))));
        let lines: Vec<_> = found.conflicts[2].line_conflicts().cloned().collect();
        let sides = (lines[0].line, lines[0].before.as_str(), lines[0].project.as_str());
        assert_eq!((sides, lines[0].conversation.as_str()), ((2, "two\n", "TWO\n"), "2\n"));

        let ids: Vec<_> = found.conflicts.iter().flat_map(|own| own.conflict_ids()).collect();
        let conversation = MergeAnswer::Side(MergeSide::Conversation);
        let mut work = MergeWork::default();
        work.choices.extend([kept(ids[0], conversation.clone()), kept(ids[1], conversation)]);
        let error = CliSessionCopies.bring(&project, &copy, &work).await.expect_err("open");
        assert_eq!(error.message(), ("session.copy_conflict", "kept.txt"));
        assert!(dir.path().join("gone.txt").exists(), "all of them or none");

        // A side that changes makes another conflict of it, and the others stay as they were.
        write(dir.path(), "kept.txt", "one\nTwo!\nthree\n");
        let again = merge().await;
        let now: Vec<_> = again.conflicts.iter().flat_map(|own| own.conflict_ids()).collect();
        assert_eq!((&now[..2], now[2] == ids[2]), (&ids[..2], false));
        work.choices.extend([kept(now[2], MergeAnswer::Text("both".to_owned()))]);
        CliSessionCopies.bring(&project, &copy, &work).await.expect("bring");
        assert_eq!(read(dir.path(), "kept.txt"), "one\nboth\nthree\n");
        assert_eq!(read(dir.path(), "far.txt"), "1\ntwo\n3\n4\n5\n6\n7\n8\nnine\n10\n");
        assert_eq!(read(dir.path(), "image.bin"), "a\0copy");
        assert!(!dir.path().join("gone.txt").exists());
    }

    #[tokio::test]
    async fn lines_that_look_like_the_ones_of_git_are_lines_of_the_file() {
        let (dir, project) = repository().await;
        let copy = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        let folder = dir.path().join(&copy.folder);
        write(&folder, "new.md", "Title\n=======\ncopy\n");
        write(dir.path(), "new.md", "Title\n=======\nproject\n");
        let found = CliSessionCopies.merge(&project, &copy).await.expect("merge");
        let FileConflict::Lines(pieces) = &found.conflicts[0].conflict else { panic!("whole") };
        let mut work = MergeWork::default();
        let id = found.conflicts[0].conflict_ids()[0].to_owned();
        work.choices.extend([kept(&id, MergeAnswer::Both)]);
        let text = merged_text(pieces, &work).expect("decided");
        assert!(text.ends_with("project\n") || text.ends_with("copy\n"), "{text}");
        assert!(!text.contains("code-studio"), "{text}");
    }

    #[tokio::test]
    async fn what_was_decided_goes_away_with_the_copy() {
        let (_dir, project) = repository().await;
        let copy = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        let works = GitMergeWorks::default();
        let load = async || works.load(&project, &copy).await;
        assert!(load().await.expect("load").is_empty());
        let change = |work: &mut MergeWork| {
            work.ask(vec!["a".to_owned()]);
            let why = "keeps both".to_owned();
            let answer = MergeAnswer::Text("x\n".to_owned());
            work.propose([("a".to_owned(), MergeProposal { answer, why })]);
            work.choices.extend([kept("b", MergeAnswer::Both)]);
            work.choices.insert("a".to_owned(), MergeChoice::Proposed);
        };
        let changed = works.change(&project, &copy, Box::new(change)).await.expect("change");
        assert_eq!((load().await.expect("load"), changed.choices.len()), (changed, 2));
        // It is not a change of the conversation.
        let changes = CliSessionCopies.changes(&project, &copy).await.expect("changes");
        assert!(changes.files.is_empty());
        CliSessionCopies.discard(&project, &copy).await.expect("discard");
        let again = CliSessionCopies.create(&project, &id(), "x").await.expect("copy");
        assert!(works.load(&project, &again).await.expect("load").is_empty());
    }
}
